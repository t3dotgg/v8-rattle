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
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::functional::EqualToVoid;
use crate::lib::map::MapI32UseCounterFeature;
use crate::lib::memory::{
    UniquePtrDefaultDelete, UniquePtrI32VectorMatcherInterface, UniquePtrStringVector, UniquePtrTaskMatcherInterface,
    UniquePtrU16MatcherInterface, UniquePtrU8VectorMatcherInterface, UniquePtrUsizeBitMask, allocator, default_delete,
    unique_ptr,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tuple::{TupleIsolateLocal, TupleTask, TupleUniquePtr, tuple_0, tuple_1_2, tuple_1_4, tuple_2, tuple_4};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::functional::function_ref::FunctionRef;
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
use crate::src::objects::swiss_hash_table_helpers::BitMask;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    universal_print_f32, universal_print_f64, universal_print_mutrtcvoid,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, FieldMatcher, HasSubstrMatcher, StartsWithMatcher, StrEqualityMatcher,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    universal_print_str, universal_print_u8,
};
use crate::testing::gmock_support::BitEqMatcherPGmockImpl;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnyOfMatcherImpl, AnythingMatcher, ContainsMatcherImpl, ElementsAreMatcherImpl, ElementsAreMatcherImplString,
    ElementsAreMatcherImplU16, ElementsAreMatcherImplU32, ElementsAreMatcherImplU8, FloatingEqMatcherImpl,
    IsNullMatcher, MatcherCastImplImpl, UnorderedElementsAreMatcherImpl,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    ComparisonBase, EqMatcher, MATCHER_BASE_STRING_VTABLE, MatchResultListener, Matcher, MatcherBase,
    MatcherBaseBuffer, MatcherBaseBufferNode, MatcherBaseBufferTask, MatcherBaseI32Span, MatcherBaseI32Vector,
    MatcherBaseIdleTask, MatcherBaseIsolate, MatcherBaseIsolate_2, MatcherBaseNode, MatcherBaseNode_2,
    MatcherBaseNode_3, MatcherBaseString, MatcherBaseTask, MatcherBaseTaskTuple, MatcherBaseU16, MatcherBaseU32,
    MatcherBaseU8, MatcherBaseUseCounterFeature, MatcherBaseUsize, MatcherBaseVTable, MatcherBaseVTableI32Span,
    MatcherBaseVTableI32Vector, MatcherBaseVTableIsolate, MatcherBaseVTableIsolate_2, MatcherBaseVTableNode_2,
    MatcherBaseVTableNode_3, MatcherBaseVTableString, MatcherBaseVTableTask, MatcherBaseVTableTaskTuple,
    MatcherBaseVTableU16, MatcherBaseVTableU32, MatcherBaseVTableU8, MatcherBaseVTableUseCounterFeature,
    MatcherBaseVTableUsize, MatcherBaseValuePolicy, MatcherBaseValuePolicyEqMatcher, MatcherBaseValuePolicyHeapObject,
    MatcherBaseValuePolicyNode, MatcherBaseValuePolicyPtr, MatcherBaseValuePolicyPtrContext,
    MatcherBaseValuePolicyPtrI32Span, MatcherBaseValuePolicyPtrI32Span_2, MatcherBaseValuePolicyPtrI32Vector,
    MatcherBaseValuePolicyPtrI32Vector_2, MatcherBaseValuePolicyPtrI32Vector_3, MatcherBaseValuePolicyPtrInt32T,
    MatcherBaseValuePolicyPtrIntPtrT, MatcherBaseValuePolicyPtrObject, MatcherBaseValuePolicyPtrSmi,
    MatcherBaseValuePolicyPtrString, MatcherBaseValuePolicyPtrTask, MatcherBaseValuePolicyPtrU16,
    MatcherBaseValuePolicyPtrU32Array, MatcherBaseValuePolicyPtrU32BitMask, MatcherBaseValuePolicyPtrU8,
    MatcherBaseValuePolicyPtrUint32T, MatcherBaseValuePolicyPtrUintPtrT, MatcherBaseValuePolicyPtrUsize,
    MatcherBaseValuePolicyPtrValue, MatcherBaseValuePolicySharedArrayBuffer, MatcherBaseValuePolicyTask,
    MatcherBaseValuePolicyTaskTuple, MatcherBaseValuePolicyUseCounterFeature, MatcherBaseVtable,
    MatcherBaseVtableI32Span, MatcherBaseVtableI32Vector, MatcherBaseVtableIdleTask, MatcherBaseVtableIsolate,
    MatcherBaseVtableIsolate_2, MatcherBaseVtableNode, MatcherBaseVtableNode_2, MatcherBaseVtableNode_3,
    MatcherBaseVtableString, MatcherBaseVtableTask, MatcherBaseVtableTaskTuple, MatcherBaseVtableU16,
    MatcherBaseVtableU32, MatcherBaseVtableU8, MatcherBaseVtableUseCounterFeature, MatcherBaseVtableUsize,
    MatcherDescriberInterface, MatcherI32Span, MatcherI32Vector, MatcherInterface, MatcherInterfaceVtable,
    MatcherIsolate, MatcherIsolate_2, MatcherNode_2, MatcherNode_3, MatcherStringVector, MatcherTask, MatcherTaskTuple,
    MatcherU16, MatcherU32, MatcherU8, MatcherUseCounterFeature, MatcherUsize, MatcherVtable, MatcherVtableI32Span,
    MatcherVtableI32Vector, MatcherVtableIsolate, MatcherVtableIsolate_2, MatcherVtableNode, MatcherVtableNode_2,
    MatcherVtableString, MatcherVtableTask, MatcherVtableTaskTuple, MatcherVtableU16, MatcherVtableU32,
    MatcherVtableU8, MatcherVtableUseCounterFeature, MatcherVtableUsize, MatchesRegexMatcher, MonomorphicImplVtable,
    PolymorphicMatcher, PolymorphicMatcherMonomorphicImpl, PolymorphicMatcherMonomorphicImplTask,
    PolymorphicMatcherMonomorphicImplVtable, SharedPayload, SharedPayloadBase, SharedPayloadI32, SharedPayloadU32,
    contains_regex, eq, eq_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, universal_print_2, universal_print_3, universal_print_5,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::RE;
use crate::third_party::inspector_protocol::crdtp::status::Status;

impl MatchResultListener {
    /// Streams x to the underlying ostream; does nothing if the ostream
    /// is NULL.
    #[inline]
    pub unsafe fn shl_call_descriptor(this: *mut Self, x: *const *const CallDescriptor) -> *mut Self {
        if !(*this).stream.is_null() {
            ostream::shl_void((*this).stream, *x as *const rt::c_void);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_node(this: *mut Self, x: *const *mut Node) -> *mut Self {
        if !(*this).stream.is_null() {
            ostream::shl_void((*this).stream, *x as *const rt::c_void);
        }
        this
    }
}

impl MatcherInterface<*const *mut i8> {
    #[inline]
    pub unsafe fn new_i8() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_I8_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const GCConfig> {
    #[inline]
    pub unsafe fn new_gc_config() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_GC_CONFIG_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_gc_config(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_F64_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const f32> {
    #[inline]
    pub unsafe fn new_f32() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_F32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_f32(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const i32> {
    #[inline]
    pub unsafe fn new_i32() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_I32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const MapI32UseCounterFeature> {
    #[inline]
    pub unsafe fn new_use_counter_feature() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_USE_COUNTER_FEATURE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_use_counter_feature(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const span<i32, *const i32>> {
    #[inline]
    pub unsafe fn new_i32_span() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_I32_SPAN_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_i32_span(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const span<i32>> {
    #[inline]
    pub unsafe fn new_i32_span_2() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_I32_SPAN_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_i32_span_2(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const string> {
    #[inline]
    pub unsafe fn new_string() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_STRING_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const unique_ptr<Task, default_delete<Task>>> {
    #[inline]
    pub unsafe fn new_task() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const UnorderedSetString> {
    #[inline]
    pub unsafe fn new_string_unordered_set() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_STRING_UNORDERED_SET_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_string_unordered_set(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const vector<i32, allocator<i32>>> {
    #[inline]
    pub unsafe fn new_i32_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_I32_VECTOR_3_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn new_string_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_STRING_VECTOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const vector<u8, allocator<u8>>> {
    #[inline]
    pub unsafe fn new_u8() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_U8_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const vector<u16, allocator<u16>>> {
    #[inline]
    pub unsafe fn new_u16() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_U16_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_u16(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const [u32; 4]> {
    #[inline]
    pub unsafe fn new_u32_array() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_U32_ARRAY_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_u32_array(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const Local<Value>> {
    #[inline]
    pub unsafe fn new_value() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_VALUE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const ConstVector<i32>> {
    #[inline]
    pub unsafe fn new_i32_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_I32_VECTOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const Vector<i32>> {
    #[inline]
    pub unsafe fn new_i32_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_I32_VECTOR_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const TNode<Context>> {
    #[inline]
    pub unsafe fn new_context() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_CONTEXT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const TNode<Int32T>> {
    #[inline]
    pub unsafe fn new_int32_t() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_INT32_T_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_int32_t(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn new_int_ptr_t() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_INT_PTR_T_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_int_ptr_t(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const TNode<Object>> {
    #[inline]
    pub unsafe fn new_object() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_OBJECT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_object(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const TNode<Smi>> {
    #[inline]
    pub unsafe fn new_smi() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_SMI_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_smi(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const TNode<Uint32T>> {
    #[inline]
    pub unsafe fn new_uint32_t() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_UINT32_T_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_uint32_t(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn new_uint_ptr_t() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_UINT_PTR_T_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_uint_ptr_t(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const TryAbortResult> {
    #[inline]
    pub unsafe fn new_try_abort_result() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_TRY_ABORT_RESULT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_try_abort_result(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const BasicBlockVector> {
    #[inline]
    pub unsafe fn new_basic_block_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_BASIC_BLOCK_VECTOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_block_vector(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const NodeVector> {
    #[inline]
    pub unsafe fn new_node_vector() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_NODE_VECTOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_node_vector(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const BasicBlock> {
    #[inline]
    pub unsafe fn new_basic_block() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_BASIC_BLOCK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_block(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const NodeInputs> {
    #[inline]
    pub unsafe fn new_node_inputs() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_NODE_INPUTS_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_node_inputs(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const NodeUses> {
    #[inline]
    pub unsafe fn new_node_uses() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_NODE_USES_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_node_uses(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const BitMask<u32, 16>> {
    #[inline]
    pub unsafe fn new_u32_bit_mask() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_U32_BIT_MASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_u32_bit_mask(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const BitMask<usize, 8, 3>> {
    #[inline]
    pub unsafe fn new_usize() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_USIZE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const Status> {
    #[inline]
    pub unsafe fn new_status() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_STATUS_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_status(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<f64> {
    #[inline]
    pub unsafe fn new_f64() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_F64_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*mut Node> {
    #[inline]
    pub unsafe fn new_node() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_NODE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<*const *mut Node> {
    #[inline]
    pub unsafe fn new_node() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_NODE_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherInterface<Status> {
    #[inline]
    pub unsafe fn new_status() -> Self {
        let mut this = Self { base: MatcherDescriberInterface::new(), _of: std::marker::PhantomData };
        this.base.vptr = rt::table!(MATCHER_INTERFACE_STATUS_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_status(this: *mut Self) {
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

/// The implementation of a matcher.
pub static MATCHER_INTERFACE_I8_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const *mut i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const *mut i8> {
            destroy: MatcherInterface::<*const *mut i8>::destroy_i8,
            delete: |p0| unsafe {
                MatcherInterface::<*const *mut i8>::destroy_i8(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_GC_CONFIG_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const GCConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const GCConfig> {
            destroy: MatcherInterface::<*const GCConfig>::destroy_gc_config,
            delete: |p0| unsafe {
                MatcherInterface::<*const GCConfig>::destroy_gc_config(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_F64_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const f64> {
            destroy: MatcherInterface::<*const f64>::destroy_f64,
            delete: |p0| unsafe {
                MatcherInterface::<*const f64>::destroy_f64(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_F32_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const f32> {
            destroy: MatcherInterface::<*const f32>::destroy_f32,
            delete: |p0| unsafe {
                MatcherInterface::<*const f32>::destroy_f32(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_I32_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const i32> {
            destroy: MatcherInterface::<*const i32>::destroy_i32,
            delete: |p0| unsafe {
                MatcherInterface::<*const i32>::destroy_i32(p0);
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
    rt::VTable<MatcherInterfaceVtable<*const MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const MapI32UseCounterFeature> {
        destroy: MatcherInterface::<*const MapI32UseCounterFeature>::destroy_use_counter_feature,
        delete: |p0| unsafe {
            MatcherInterface::<*const MapI32UseCounterFeature>::destroy_use_counter_feature(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_I32_SPAN_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<*const span<i32, *const i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const span<i32, *const i32>> {
        destroy: MatcherInterface::<*const span<i32, *const i32>>::destroy_i32_span,
        delete: |p0| unsafe {
            MatcherInterface::<*const span<i32, *const i32>>::destroy_i32_span(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_I32_SPAN_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const span<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const span<i32>> {
            destroy: MatcherInterface::<*const span<i32>>::destroy_i32_span_2,
            delete: |p0| unsafe {
                MatcherInterface::<*const span<i32>>::destroy_i32_span_2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_STRING_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const string> {
            destroy: MatcherInterface::<*const string>::destroy_string,
            delete: |p0| unsafe {
                MatcherInterface::<*const string>::destroy_string(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_TASK_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<*const unique_ptr<Task, default_delete<Task>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const unique_ptr<Task, default_delete<Task>>> {
        destroy: MatcherInterface::<*const unique_ptr<Task, default_delete<Task>>>::destroy_task,
        delete: |p0| unsafe {
            MatcherInterface::<*const unique_ptr<Task, default_delete<Task>>>::destroy_task(p0);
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
    rt::VTable<MatcherInterfaceVtable<*const UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const UnorderedSetString> {
        destroy: MatcherInterface::<*const UnorderedSetString>::destroy_string_unordered_set,
        delete: |p0| unsafe {
            MatcherInterface::<*const UnorderedSetString>::destroy_string_unordered_set(p0);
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
    rt::VTable<MatcherInterfaceVtable<*const vector<i32, allocator<i32>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const vector<i32, allocator<i32>>> {
        destroy: MatcherInterface::<*const vector<i32, allocator<i32>>>::destroy_i32_vector,
        delete: |p0| unsafe {
            MatcherInterface::<*const vector<i32, allocator<i32>>>::destroy_i32_vector(p0);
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
    rt::VTable<MatcherInterfaceVtable<*const vector<string, allocator<string>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const vector<string, allocator<string>>> {
        destroy: MatcherInterface::<*const vector<string, allocator<string>>>::destroy_string_vector,
        delete: |p0| unsafe {
            MatcherInterface::<*const vector<string, allocator<string>>>::destroy_string_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_U8_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<*const vector<u8, allocator<u8>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const vector<u8, allocator<u8>>> {
        destroy: MatcherInterface::<*const vector<u8, allocator<u8>>>::destroy_u8,
        delete: |p0| unsafe {
            MatcherInterface::<*const vector<u8, allocator<u8>>>::destroy_u8(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_U16_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<*const vector<u16, allocator<u16>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const vector<u16, allocator<u16>>> {
        destroy: MatcherInterface::<*const vector<u16, allocator<u16>>>::destroy_u16,
        delete: |p0| unsafe {
            MatcherInterface::<*const vector<u16, allocator<u16>>>::destroy_u16(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const [u32; 4]>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const [u32; 4]> {
            destroy: MatcherInterface::<*const [u32; 4]>::destroy_u32_array,
            delete: |p0| unsafe {
                MatcherInterface::<*const [u32; 4]>::destroy_u32_array(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_VALUE_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const Local<Value>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const Local<Value>> {
            destroy: MatcherInterface::<*const Local<Value>>::destroy_value,
            delete: |p0| unsafe {
                MatcherInterface::<*const Local<Value>>::destroy_value(p0);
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
    rt::VTable<MatcherInterfaceVtable<*const ConstVector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const ConstVector<i32>> {
        destroy: MatcherInterface::<*const ConstVector<i32>>::destroy_i32_vector,
        delete: |p0| unsafe {
            MatcherInterface::<*const ConstVector<i32>>::destroy_i32_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_I32_VECTOR_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const Vector<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const Vector<i32>> {
            destroy: MatcherInterface::<*const Vector<i32>>::destroy_i32_vector,
            delete: |p0| unsafe {
                MatcherInterface::<*const Vector<i32>>::destroy_i32_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_CONTEXT_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const TNode<Context>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const TNode<Context>> {
            destroy: MatcherInterface::<*const TNode<Context>>::destroy_context,
            delete: |p0| unsafe {
                MatcherInterface::<*const TNode<Context>>::destroy_context(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_INT32_T_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const TNode<Int32T>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const TNode<Int32T>> {
            destroy: MatcherInterface::<*const TNode<Int32T>>::destroy_int32_t,
            delete: |p0| unsafe {
                MatcherInterface::<*const TNode<Int32T>>::destroy_int32_t(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_INT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const TNode<IntPtrT>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const TNode<IntPtrT>> {
            destroy: MatcherInterface::<*const TNode<IntPtrT>>::destroy_int_ptr_t,
            delete: |p0| unsafe {
                MatcherInterface::<*const TNode<IntPtrT>>::destroy_int_ptr_t(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_OBJECT_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const TNode<Object>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const TNode<Object>> {
            destroy: MatcherInterface::<*const TNode<Object>>::destroy_object,
            delete: |p0| unsafe {
                MatcherInterface::<*const TNode<Object>>::destroy_object(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_SMI_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const TNode<Smi>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const TNode<Smi>> {
            destroy: MatcherInterface::<*const TNode<Smi>>::destroy_smi,
            delete: |p0| unsafe {
                MatcherInterface::<*const TNode<Smi>>::destroy_smi(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_UINT32_T_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const TNode<Uint32T>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const TNode<Uint32T>> {
            destroy: MatcherInterface::<*const TNode<Uint32T>>::destroy_uint32_t,
            delete: |p0| unsafe {
                MatcherInterface::<*const TNode<Uint32T>>::destroy_uint32_t(p0);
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
    rt::VTable<MatcherInterfaceVtable<*const TNode<UintPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const TNode<UintPtrT>> {
        destroy: MatcherInterface::<*const TNode<UintPtrT>>::destroy_uint_ptr_t,
        delete: |p0| unsafe {
            MatcherInterface::<*const TNode<UintPtrT>>::destroy_uint_ptr_t(p0);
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
    rt::VTable<MatcherInterfaceVtable<*const TryAbortResult>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const TryAbortResult> {
        destroy: MatcherInterface::<*const TryAbortResult>::destroy_try_abort_result,
        delete: |p0| unsafe {
            MatcherInterface::<*const TryAbortResult>::destroy_try_abort_result(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_BASIC_BLOCK_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<*const BasicBlockVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const BasicBlockVector> {
        destroy: MatcherInterface::<*const BasicBlockVector>::destroy_basic_block_vector,
        delete: |p0| unsafe {
            MatcherInterface::<*const BasicBlockVector>::destroy_basic_block_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_NODE_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const NodeVector>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const NodeVector> {
            destroy: MatcherInterface::<*const NodeVector>::destroy_node_vector,
            delete: |p0| unsafe {
                MatcherInterface::<*const NodeVector>::destroy_node_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_BASIC_BLOCK_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const BasicBlock>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const BasicBlock> {
            destroy: MatcherInterface::<*const BasicBlock>::destroy_basic_block,
            delete: |p0| unsafe {
                MatcherInterface::<*const BasicBlock>::destroy_basic_block(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_NODE_INPUTS_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const NodeInputs>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const NodeInputs> {
            destroy: MatcherInterface::<*const NodeInputs>::destroy_node_inputs,
            delete: |p0| unsafe {
                MatcherInterface::<*const NodeInputs>::destroy_node_inputs(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_NODE_USES_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const NodeUses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const NodeUses> {
            destroy: MatcherInterface::<*const NodeUses>::destroy_node_uses,
            delete: |p0| unsafe {
                MatcherInterface::<*const NodeUses>::destroy_node_uses(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_U32_BIT_MASK_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<*const BitMask<u32, 16>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const BitMask<u32, 16>> {
        destroy: MatcherInterface::<*const BitMask<u32, 16>>::destroy_u32_bit_mask,
        delete: |p0| unsafe {
            MatcherInterface::<*const BitMask<u32, 16>>::destroy_u32_bit_mask(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_USIZE_VTABLE: rt::Const<(
    rt::VTable<MatcherInterfaceVtable<*const BitMask<usize, 8, 3>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherInterfaceVtable::<*const BitMask<usize, 8, 3>> {
        destroy: MatcherInterface::<*const BitMask<usize, 8, 3>>::destroy_usize,
        delete: |p0| unsafe {
            MatcherInterface::<*const BitMask<usize, 8, 3>>::destroy_usize(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static MATCHER_INTERFACE_STATUS_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const Status> {
            destroy: MatcherInterface::<*const Status>::destroy_status,
            delete: |p0| unsafe {
                MatcherInterface::<*const Status>::destroy_status(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_F64_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<f64> {
            destroy: MatcherInterface::<f64>::destroy_f64,
            delete: |p0| unsafe {
                MatcherInterface::<f64>::destroy_f64(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_NODE_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*mut Node> {
            destroy: MatcherInterface::<*mut Node>::destroy_node,
            delete: |p0| unsafe {
                MatcherInterface::<*mut Node>::destroy_node(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_NODE_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<*const *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<*const *mut Node> {
            destroy: MatcherInterface::<*const *mut Node>::destroy_node,
            delete: |p0| unsafe {
                MatcherInterface::<*const *mut Node>::destroy_node(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

pub static MATCHER_INTERFACE_STATUS_2_VTABLE: rt::Const<(rt::VTable<MatcherInterfaceVtable<Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherInterfaceVtable::<Status> {
            destroy: MatcherInterface::<Status>::destroy_status,
            delete: |p0| unsafe {
                MatcherInterface::<Status>::destroy_status(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: |p0, p1, p2| rt::pure_virtual(),
        },
    },));

impl SharedPayload<EqMatcher<string>> {
    #[inline]
    pub unsafe fn new(v: *const EqMatcher<string>) -> Self {
        Self { base: SharedPayloadBase::new(), value: EqMatcher::<string>::new_copy(v) }
    }
}

impl SharedPayload<EqMatcher<FieldAccess>> {
    #[inline]
    pub unsafe fn from_move_field_access(v: *mut EqMatcher<FieldAccess>) -> Self {
        Self { base: SharedPayloadBase::new(), value: *v }
    }

    #[inline]
    pub unsafe fn destroy_with_shared_field_access(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const *mut i8>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_i8(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const GCConfig>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_gc_config(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const f64>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_f64(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const f32>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_f32(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const i32>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_i32_matcher_interface(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const MapI32UseCounterFeature>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_use_counter_feature(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadI32 {
    #[inline]
    pub unsafe fn destroy_with_shared_i32_span(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const span<i32>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_i32_span_2(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const string>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_string_matcher_interface(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrTaskMatcherInterface> {
    #[inline]
    pub unsafe fn destroy_with_shared_task(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const UnorderedSetString>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_string_unordered_set(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrI32VectorMatcherInterface> {
    #[inline]
    pub unsafe fn destroy_with_shared_i32_vector(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrStringVector> {
    #[inline]
    pub unsafe fn destroy_with_shared_string_vector(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrU8VectorMatcherInterface> {
    #[inline]
    pub unsafe fn destroy_with_shared_u8(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrU16MatcherInterface> {
    #[inline]
    pub unsafe fn destroy_with_shared_u16(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const [u32; 4]>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_u32_array(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const Local<Value>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_value(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const ConstVector<i32>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_i32_vector(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const Vector<i32>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_i32_vector(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Context>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_context(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Int32T>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_int32_t(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const TNode<IntPtrT>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_int_ptr_t(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Object>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_object(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Smi>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_smi(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Uint32T>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_uint32_t(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const TNode<UintPtrT>>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_uint_ptr_t(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const TryAbortResult>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_try_abort_result(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const BasicBlockVector>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_basic_block_vector(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const NodeVector>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_node_vector(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const BasicBlock>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_basic_block(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const NodeInputs>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_node_inputs(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const NodeUses>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_node_uses(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayloadU32 {
    #[inline]
    pub unsafe fn destroy_with_shared_u32_bit_mask(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrUsizeBitMask> {
    #[inline]
    pub unsafe fn destroy_with_shared_usize(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const Status>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_status(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<f64>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_f64(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*mut Node>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_node(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const *mut Node>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_node(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl SharedPayload<UniquePtrDefaultDelete<MatcherInterface<Status>>> {
    #[inline]
    pub unsafe fn destroy_with_shared_status(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

impl MatcherBaseValuePolicyEqMatcher<FieldAccess, EqMatcher<FieldAccess>> {
    #[inline]
    pub unsafe fn init(m: *mut MatcherBase<FieldAccess>, arg: *mut EqMatcher<FieldAccess>) {
        *(*m).buffer.shared() = rt::new_at(
            rt::operator_new(size_of::<SharedPayload<EqMatcher<FieldAccess>>>())
                as *mut SharedPayload<EqMatcher<FieldAccess>>,
            SharedPayload::<EqMatcher<FieldAccess>>::from_move_field_access(arg),
        ) as *mut SharedPayloadBase;
    }
}

impl MatcherBase<*const *mut i8, *mut i8> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    /// Constructs a matcher from its implementation.
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const *mut i8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_I8_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut i8, *mut i8>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const *mut i8>);
        Self::init::<
            *const MatcherInterface<*const *mut i8>,
            MatcherBaseValuePolicyPtr<*const *mut i8, *const MatcherInterface<*const *mut i8>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_I8_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i8(
        m: *const Self,
        value: *const *mut i8,
        listener: *mut MatchResultListener,
    ) -> bool {
        PolymorphicMatcherMonomorphicImpl::<StrEqualityMatcher, *const *mut i8>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const *mut i8, *const MatcherInterface<*const *mut i8>>::get::<*mut i8>(m)
                as *const PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, *const *mut i8>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const *mut i8, PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, *const *mut i8>, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const *mut i8>,
            MatcherInterface<*const *mut i8>,
            1,
            MatcherBaseValuePolicyPtr<*const *mut i8, *const MatcherInterface<*const *mut i8>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut i8, *mut i8> { V_TABLE_I8.p() }
}

impl MatcherBase<*const EmbedderStackState, EmbedderStackState> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const EmbedderStackState>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<EmbedderStackState>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const EmbedderStackState>);
        // NOLINT
        Self::init::<
            EqMatcher<EmbedderStackState>,
            MatcherBaseValuePolicy<*const EmbedderStackState, EqMatcher<EmbedderStackState>>,
        >(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_embedder_stack_state(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_embedder_stack_state(
        p0: *const Self,
        p1: *const EmbedderStackState,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<
            EmbedderStackState,
            MatcherBaseValuePolicy<*const EmbedderStackState, EqMatcher<EmbedderStackState>>,
        >(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_embedder_stack_state(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher_2(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_embedder_stack_state(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<EmbedderStackState>,
            MatcherBase<*const EmbedderStackState, EmbedderStackState>,
            0,
            MatcherBaseValuePolicy<*const EmbedderStackState, EqMatcher<EmbedderStackState>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState> {
        V_TABLE_EMBEDDER_STACK_STATE.p()
    }
}

impl MatcherBase<*const f64, f64> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const f64, f64>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const f64>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_F64_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const f64>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_F64_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const f64, f64>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const f64>);
        Self::init::<
            *const MatcherInterface<*const f64>,
            MatcherBaseValuePolicyPtr<*const f64, *const MatcherInterface<*const f64>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<f64>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_F64_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const f64, f64>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const f64>);
        // NOLINT
        Self::init::<EqMatcher<f64>, MatcherBaseValuePolicy<*const f64, EqMatcher<f64>>>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_F64_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_f64(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<f64, MatcherBaseValuePolicy<*const f64, EqMatcher<f64>>>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_f64(
        m: *const Self,
        value: *const f64,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherInterface::<*const f64>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const f64, *const MatcherInterface<*const f64>>::get::<f64>(m),
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_f64(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_matcher_interface(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_f64_eq_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<f64>,
            MatcherBaseValuePolicy<*const f64, EqMatcher<f64>>,
            EqMatcher<f64>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_f64(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const f64>,
            MatcherInterface<*const f64>,
            1,
            MatcherBaseValuePolicyPtr<*const f64, *const MatcherInterface<*const f64>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_f64_eq_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<f64>,
            MatcherBase<*const f64, f64>,
            0,
            MatcherBaseValuePolicy<*const f64, EqMatcher<f64>>,
        >(m)
    }
}

impl MatcherBase<*const i32, i32> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const i32, i32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const i32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_I32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const i32, i32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const i32>);
        Self::init::<
            *const MatcherInterface<*const i32>,
            MatcherBaseValuePolicyPtr<*const i32, *const MatcherInterface<*const i32>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const i32, i32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const i32>);
        // NOLINT
        Self::init::<EqMatcher<i32>, MatcherBaseValuePolicy<*const i32, EqMatcher<i32>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_I32_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_I32_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const i32, i32>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_i32(
        p0: *const Self,
        p1: *const i32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<i32, MatcherBaseValuePolicy<*const i32, EqMatcher<i32>>>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_matcher_interface(
        m: *const Self,
        value: *const i32,
        listener: *mut MatchResultListener,
    ) -> bool {
        AnyOfMatcherImpl::<*const i32, Matcher<*const i32, i32>>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const i32, *const MatcherInterface<*const i32>>::get::<i32>(m)
                as *const AnyOfMatcherImpl<*const i32, Matcher<*const i32, i32>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_i32(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const i32, AnyOfMatcherImpl<*const i32, Matcher<*const i32, i32>>, ()>(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_i32_eq_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher::<i32>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_i32(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const i32>,
            MatcherInterface<*const i32>,
            1,
            MatcherBaseValuePolicyPtr<*const i32, *const MatcherInterface<*const i32>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_i32_eq_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<i32>,
            MatcherBase<*const i32, i32>,
            0,
            MatcherBaseValuePolicy<*const i32, EqMatcher<i32>>,
        >(m)
    }
}

impl MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const MapI32UseCounterFeature>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_MAP_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const MapI32UseCounterFeature, MapI32UseCounterFeature>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const MapI32UseCounterFeature>);
        Self::init::<
            *const MatcherInterface<*const MapI32UseCounterFeature>,
            MatcherBaseValuePolicyPtr<
                *const MapI32UseCounterFeature,
                *const MatcherInterface<*const MapI32UseCounterFeature>,
            >,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_use_counter_feature_map(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_MAP_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_use_counter_feature(
        m: *const Self,
        value: *const MapI32UseCounterFeature,
        listener: *mut MatchResultListener,
    ) -> bool {
        <UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>>::match_and_explain(
            MatcherBaseValuePolicyPtr::<
                *const MapI32UseCounterFeature,
                *const MatcherInterface<*const MapI32UseCounterFeature>,
            >::get::<MapI32UseCounterFeature>(m)
                as *const UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_use_counter_feature(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<
            *const MapI32UseCounterFeature,
            UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>,
            (),
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_use_counter_feature(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const MapI32UseCounterFeature>,
            MatcherInterface<*const MapI32UseCounterFeature>,
            1,
            MatcherBaseValuePolicyPtr<
                *const MapI32UseCounterFeature,
                *const MatcherInterface<*const MapI32UseCounterFeature>,
            >,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
        V_TABLE_USE_COUNTER_FEATURE_MAP.p()
    }
}

impl MatcherBaseUseCounterFeature {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTableUseCounterFeature>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const pair<UseCounterFeature, i32>>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<pair<UseCounterFeature, i32>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableUseCounterFeature>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const pair<UseCounterFeature, i32>>);
        // NOLINT
        Self::init::<EqMatcher<pair<UseCounterFeature, i32>>, MatcherBaseValuePolicyUseCounterFeature>(this, m);
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTableUseCounterFeature>();
        this
    }

    #[inline]
    pub unsafe fn destroy_use_counter_feature_pair(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_use_counter_feature(
        p0: *const Self,
        p1: *const pair<UseCounterFeature, i32>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<pair<UseCounterFeature, i32>, MatcherBaseValuePolicyUseCounterFeature>(
            p0, *p1, p2,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_use_counter_feature(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<pair<UseCounterFeature, i32>>::describe_negation_to_use_counter_feature(
                MatcherBaseValuePolicyUseCounterFeature::get::<pair<UseCounterFeature, i32>>(m)
                    as *const ComparisonBase<pair<UseCounterFeature, i32>>,
                os,
            );
        } else {
            ComparisonBase::<pair<UseCounterFeature, i32>>::describe_to_use_counter_feature(
                MatcherBaseValuePolicyUseCounterFeature::get::<pair<UseCounterFeature, i32>>(m)
                    as *const ComparisonBase<pair<UseCounterFeature, i32>>,
                os,
            );
        }
    }

    pub unsafe fn get_describer_impl_by_pointer_use_counter_feature_pair(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<pair<UseCounterFeature, i32>>,
            Self,
            0,
            MatcherBaseValuePolicyUseCounterFeature,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUseCounterFeature {
        V_TABLE_USE_COUNTER_FEATURE_PAIR.p()
    }
}

impl MatcherBaseI32Span {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const span<i32, *const i32>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_SPAN_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableI32Span>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const span<i32, *const i32>>);
        Self::init::<*const MatcherInterface<*const span<i32, *const i32>>, MatcherBaseValuePolicyPtrI32Span>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_i32_span(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_SPAN_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_span(
        m: *const Self,
        value: *const span<i32, *const i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        <ElementsAreMatcherImpl<*const span<i32, *const i32>>>::match_and_explain(
            MatcherBaseValuePolicyPtrI32Span::get::<span<i32, *const i32>>(m)
                as *const ElementsAreMatcherImpl<*const span<i32, *const i32>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_i32_span(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const span<i32, *const i32>, ElementsAreMatcherImpl<*const span<i32, *const i32>>, i32>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_i32_span(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const span<i32, *const i32>>,
            MatcherInterface<*const span<i32, *const i32>>,
            1,
            MatcherBaseValuePolicyPtrI32Span,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Span { V_TABLE_I32_SPAN_2.p() }
}

impl MatcherBase<*const span<i32>, span<i32>> {
    pub unsafe fn describe_to_by_pointer_2(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer_2(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_i32(this: *mut Self, mut impl_: *const MatcherInterface<*const span<i32>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_SPAN_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const span<i32>, span<i32>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const span<i32>>);
        Self::init::<*const MatcherInterface<*const span<i32>>, MatcherBaseValuePolicyPtrI32Span_2>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_i32_span_2(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_SPAN_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_span_2(
        m: *const Self,
        value: *const span<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        <ElementsAreMatcherImpl<*const span<i32>>>::match_and_explain_i32(
            MatcherBaseValuePolicyPtrI32Span_2::get::<span<i32>>(m) as *const ElementsAreMatcherImpl<*const span<i32>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_i32_span_2(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const span<i32>, ElementsAreMatcherImpl<*const span<i32>>, i32>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_i32_span_2(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const span<i32>>,
            MatcherInterface<*const span<i32>>,
            1,
            MatcherBaseValuePolicyPtrI32Span_2,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table_i32(this: *mut Self) -> *const MatcherBaseVTable<*const span<i32>, span<i32>> {
        V_TABLE_I32_SPAN.p()
    }
}

impl MatcherBase<*const tuple_0, tuple_0> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_TUPLE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const tuple_0, tuple_0>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple_0>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    /// If the implementation uses a listener, call that.
    #[inline]
    pub unsafe fn match_and_explain_impl_tuple(
        m: *const Self,
        value: tuple_0,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const tuple_0, AnythingMatcher>::get::<tuple_0>(m))
            .match_and_explain::<tuple_0>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn match_and_explain_impl_plain_anything_matcher(
        p0: *const Self,
        p1: *const tuple_0,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_tuple(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_tuple(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_tuple(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*const tuple_0, tuple_0>,
            0,
            MatcherBaseValuePolicy<*const tuple_0, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const tuple_0, tuple_0> {
        V_TABLE_ANYTHING_MATCHER_TUPLE.p()
    }
}

impl MatcherBase<*const TupleEmbedderStackState, TupleEmbedderStackState> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn destroy_embedder_stack_state_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*const TupleGCConfig, TupleGCConfig> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_GC_CONFIG_TUPLE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TupleGCConfig, TupleGCConfig>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TupleGCConfig>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_gc_config_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_GC_CONFIG_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_gc_config_tuple(
        m: *const Self,
        value: *const TupleGCConfig,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const TupleGCConfig, AnythingMatcher>::get::<TupleGCConfig>(m))
            .match_and_explain::<*const TupleGCConfig>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn describe_impl_by_pointer_gc_config(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_gc_config(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*const TupleGCConfig, TupleGCConfig>,
            0,
            MatcherBaseValuePolicy<*const TupleGCConfig, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TupleGCConfig, TupleGCConfig> {
        V_TABLE_ANYTHING_MATCHER_GC_CONFIG_TUPLE.p()
    }
}

impl MatcherBase<*const TupleF64, TupleF64> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_F64_TUPLE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TupleF64, TupleF64>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TupleF64>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_f64_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_F64_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_f64(
        m: *const Self,
        value: *const TupleF64,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const TupleF64, AnythingMatcher>::get::<TupleF64>(m))
            .match_and_explain::<*const TupleF64>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn describe_impl_by_pointer_f64_tuple(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_f64_tuple(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*const TupleF64, TupleF64>,
            0,
            MatcherBaseValuePolicy<*const TupleF64, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TupleF64, TupleF64> {
        V_TABLE_ANYTHING_MATCHER_F64.p()
    }
}

impl MatcherBaseIdleTask {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn destroy_idle_task_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_IDLE_TASK_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBaseTaskTuple {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_TASK_TUPLE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableTaskTuple>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferTask);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_task_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_TASK_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_task_tuple(
        m: *const Self,
        value: *const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyTaskTuple::get::<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>(m))
            .match_and_explain::<*const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>(
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn describe_impl_by_pointer_task(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_task(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<AnythingMatcher, Self, 0, MatcherBaseValuePolicyTaskTuple>(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableTaskTuple {
        V_TABLE_ANYTHING_MATCHER_TASK_TUPLE.p()
    }
}

impl MatcherBase<*const TupleTask, TupleTask> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn destroy_task_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_TASK_TUPLE_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*const tuple_1_4, tuple_1_4> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_USIZE_TUPLE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const tuple_1_4, tuple_1_4>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple_1_4>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_usize_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_USIZE_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_usize(
        m: *const Self,
        value: *const tuple_1_4,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const tuple_1_4, AnythingMatcher>::get::<tuple_1_4>(m))
            .match_and_explain::<*const tuple_1_4>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn describe_impl_by_pointer_usize(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_usize(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*const tuple_1_4, tuple_1_4>,
            0,
            MatcherBaseValuePolicy<*const tuple_1_4, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const tuple_1_4, tuple_1_4> {
        V_TABLE_ANYTHING_MATCHER_USIZE.p()
    }
}

impl MatcherBase<*const TupleIsolateU32, TupleIsolateU32> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_TUPLE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TupleIsolateU32, TupleIsolateU32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TupleIsolateU32>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_isolate_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate_tuple(
        m: *const Self,
        value: *const TupleIsolateU32,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const TupleIsolateU32, AnythingMatcher>::get::<TupleIsolateU32>(m))
            .match_and_explain::<*const TupleIsolateU32>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn describe_impl_by_pointer_isolate(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_isolate(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*const TupleIsolateU32, TupleIsolateU32>,
            0,
            MatcherBaseValuePolicy<*const TupleIsolateU32, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TupleIsolateU32, TupleIsolateU32> {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_2.p()
    }
}

impl MatcherBaseIsolate {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_TUPLE_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableIsolate>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TupleIsolateLocal<Local<v8_object::Object>>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_isolate_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_TUPLE_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate_tuple(
        m: *const Self,
        value: *const TupleIsolateLocal<Local<v8_object::Object>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const TupleIsolateLocal<Local<v8_object::Object>>, AnythingMatcher>::get::<
            TupleIsolateLocal<Local<v8_object::Object>>,
        >(m))
        .match_and_explain::<*const TupleIsolateLocal<Local<v8_object::Object>>>(
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn describe_impl_by_pointer_isolate(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_isolate(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            Self,
            0,
            MatcherBaseValuePolicy<*const TupleIsolateLocal<Local<v8_object::Object>>, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableIsolate {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_3.p()
    }
}

impl MatcherBaseIsolate_2 {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_TUPLE_3_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableIsolate_2>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TupleIsolateLocal<Local<SharedArrayBuffer>>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_isolate_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_TUPLE_3_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate_tuple(
        m: *const Self,
        value: *const TupleIsolateLocal<Local<SharedArrayBuffer>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, AnythingMatcher>::get::<
            TupleIsolateLocal<Local<SharedArrayBuffer>>,
        >(m))
        .match_and_explain::<*const TupleIsolateLocal<Local<SharedArrayBuffer>>>(
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn describe_impl_by_pointer_isolate(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_isolate(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            Self,
            0,
            MatcherBaseValuePolicy<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableIsolate_2 {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_4.p()
    }
}

impl MatcherBase<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_TUPLE_4_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple_1_2<*mut Isolate>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_isolate_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_TUPLE_4_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate_tuple(
        m: *const Self,
        value: *const tuple_1_2<*mut Isolate>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const tuple_1_2<*mut Isolate>, AnythingMatcher>::get::<tuple_1_2<*mut Isolate>>(m))
            .match_and_explain::<*const tuple_1_2<*mut Isolate>>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn describe_impl_by_pointer_isolate(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_isolate(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>,
            0,
            MatcherBaseValuePolicy<*const tuple_1_2<*mut Isolate>, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> {
        V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE.p()
    }
}

impl MatcherBase<*const TupleFnFunctionRef, TupleFnFunctionRef> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn destroy_fn_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_FN_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBaseNode {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn destroy_node_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_TUPLE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBaseNode_2 {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_TUPLE_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableNode_2>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferNode);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_node_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_TUPLE_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node_tuple(
        m: *const Self,
        value: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyNode::get::<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>(m))
            .match_and_explain::<*const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>(
                value,
                MatchResultListener::stream(listener),
            )
    }

    pub unsafe fn describe_impl_by_pointer_node(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_node(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<AnythingMatcher, Self, 0, MatcherBaseValuePolicyNode>(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableNode_2 {
        V_TABLE_ANYTHING_MATCHER_NODE_TUPLE_3.p()
    }
}

impl MatcherBaseNode_3 {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_TUPLE_3_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableNode_3>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple_2<*mut Node, *mut Node>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_node_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_TUPLE_3_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node_tuple(
        m: *const Self,
        value: *const tuple_2<*mut Node, *mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const tuple_2<*mut Node, *mut Node>, AnythingMatcher>::get::<
            tuple_2<*mut Node, *mut Node>,
        >(m))
        .match_and_explain::<*const tuple_2<*mut Node, *mut Node>>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn describe_impl_by_pointer_node(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_node(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            Self,
            0,
            MatcherBaseValuePolicy<*const tuple_2<*mut Node, *mut Node>, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableNode_3 {
        V_TABLE_ANYTHING_MATCHER_NODE_TUPLE_2.p()
    }
}

impl MatcherBase<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_TUPLE_4_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const tuple_1_2<*mut Node>>);
        // NOLINT
        Self::init_2::<AnythingMatcher>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_node_tuple(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_TUPLE_4_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node_tuple(
        m: *const Self,
        value: *const tuple_1_2<*mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<*const tuple_1_2<*mut Node>, AnythingMatcher>::get::<tuple_1_2<*mut Node>>(m))
            .match_and_explain::<*const tuple_1_2<*mut Node>>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn describe_impl_by_pointer_node(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_node(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>,
            0,
            MatcherBaseValuePolicy<*const tuple_1_2<*mut Node>, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>> {
        V_TABLE_ANYTHING_MATCHER_NODE_TUPLE.p()
    }
}

impl MatcherBaseTask {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const unique_ptr<Task, default_delete<Task>>>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_TASK_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableTask>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const unique_ptr<Task, default_delete<Task>>>);
        Self::init::<
            *const MatcherInterface<*const unique_ptr<Task, default_delete<Task>>>,
            MatcherBaseValuePolicyPtrTask,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_TASK_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_task(
        m: *const Self,
        value: *const unique_ptr<Task, default_delete<Task>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        PolymorphicMatcherMonomorphicImplTask::match_and_explain(
            MatcherBaseValuePolicyPtrTask::get::<unique_ptr<Task, default_delete<Task>>>(m)
                as *const PolymorphicMatcherMonomorphicImplTask,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_task_matcher_base(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const unique_ptr<Task, default_delete<Task>>, PolymorphicMatcherMonomorphicImplTask, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_task_matcher_base(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const unique_ptr<Task, default_delete<Task>>>,
            MatcherInterface<*const unique_ptr<Task, default_delete<Task>>>,
            1,
            MatcherBaseValuePolicyPtrTask,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableTask { V_TABLE_TASK.p() }
}

impl MatcherBase<*const UnorderedSetString, UnorderedSetString> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const UnorderedSetString>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_UNORDERED_SET_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const UnorderedSetString, UnorderedSetString>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const UnorderedSetString>);
        Self::init::<
            *const MatcherInterface<*const UnorderedSetString>,
            MatcherBaseValuePolicyPtr<*const UnorderedSetString, *const MatcherInterface<*const UnorderedSetString>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_string_unordered_set(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_UNORDERED_SET_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_string_unordered_set(
        m: *const Self,
        value: *const UnorderedSetString,
        listener: *mut MatchResultListener,
    ) -> bool {
        PolymorphicMatcherMonomorphicImpl::<IsEmptyMatcher, *const UnorderedSetString>::match_and_explain(MatcherBaseValuePolicyPtr::<*const UnorderedSetString, *const MatcherInterface<*const UnorderedSetString>>::get::<UnorderedSetString>(m) as *const PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, *const UnorderedSetString>, value, listener)
    }

    pub unsafe fn describe_impl_by_pointer_string_unordered_set(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<
            *const UnorderedSetString,
            PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, *const UnorderedSetString>,
            (),
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_unordered_set(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const UnorderedSetString>,
            MatcherInterface<*const UnorderedSetString>,
            1,
            MatcherBaseValuePolicyPtr<*const UnorderedSetString, *const MatcherInterface<*const UnorderedSetString>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const UnorderedSetString, UnorderedSetString> {
        V_TABLE_STRING_UNORDERED_SET.p()
    }
}

impl MatcherBaseI32Vector {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const vector<i32, allocator<i32>>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_VECTOR_3_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableI32Vector>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const vector<i32, allocator<i32>>>);
        Self::init::<*const MatcherInterface<*const vector<i32, allocator<i32>>>, MatcherBaseValuePolicyPtrI32Vector>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_VECTOR_3_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_vector(
        m: *const Self,
        value: *const vector<i32, allocator<i32>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        <ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>>::match_and_explain(
            MatcherBaseValuePolicyPtrI32Vector::get::<vector<i32, allocator<i32>>>(m)
                as *const ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_i32_vector(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<
            *const vector<i32, allocator<i32>>,
            ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>,
            i32,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_i32_vector(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const vector<i32, allocator<i32>>>,
            MatcherInterface<*const vector<i32, allocator<i32>>>,
            1,
            MatcherBaseValuePolicyPtrI32Vector,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Vector { V_TABLE_I32_VECTOR_3.p() }
}

impl MatcherBaseString {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        mut impl_: *const MatcherInterface<*const vector<string, allocator<string>>>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VECTOR_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableString>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const vector<string, allocator<string>>>);
        Self::init::<*const MatcherInterface<*const vector<string, allocator<string>>>, MatcherBaseValuePolicyPtrString>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VECTOR_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_string_vector(
        m: *const Self,
        value: *const vector<string, allocator<string>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ElementsAreMatcherImplString::match_and_explain(
            MatcherBaseValuePolicyPtrString::get::<vector<string, allocator<string>>>(m)
                as *const ElementsAreMatcherImplString,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_string_vector(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const vector<string, allocator<string>>, ElementsAreMatcherImplString, string>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_string_vector(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const vector<string, allocator<string>>>,
            MatcherInterface<*const vector<string, allocator<string>>>,
            1,
            MatcherBaseValuePolicyPtrString,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableString { V_TABLE_STRING_VECTOR.p() }
}

impl MatcherBaseU8 {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const vector<u8, allocator<u8>>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_U8_VECTOR_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableU8>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const vector<u8, allocator<u8>>>);
        Self::init::<*const MatcherInterface<*const vector<u8, allocator<u8>>>, MatcherBaseValuePolicyPtrU8>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_u8_vector(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_U8_VECTOR_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_u8(
        m: *const Self,
        value: *const vector<u8, allocator<u8>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ElementsAreMatcherImplU8::match_and_explain_u8(
            MatcherBaseValuePolicyPtrU8::get::<vector<u8, allocator<u8>>>(m) as *const ElementsAreMatcherImplU8,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_u8(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const vector<u8, allocator<u8>>, ElementsAreMatcherImplU8, u8>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_u8(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const vector<u8, allocator<u8>>>,
            MatcherInterface<*const vector<u8, allocator<u8>>>,
            1,
            MatcherBaseValuePolicyPtrU8,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableU8 { V_TABLE_U8_VECTOR.p() }
}

impl MatcherBaseU16 {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const vector<u16, allocator<u16>>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_U16_VECTOR_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableU16>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const vector<u16, allocator<u16>>>);
        Self::init::<*const MatcherInterface<*const vector<u16, allocator<u16>>>, MatcherBaseValuePolicyPtrU16>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_u16_vector(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_U16_VECTOR_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_u16(
        m: *const Self,
        value: *const vector<u16, allocator<u16>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ElementsAreMatcherImplU16::match_and_explain(
            MatcherBaseValuePolicyPtrU16::get::<vector<u16, allocator<u16>>>(m) as *const ElementsAreMatcherImplU16,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_u16(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const vector<u16, allocator<u16>>, ElementsAreMatcherImplU16, u16>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_u16(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const vector<u16, allocator<u16>>>,
            MatcherInterface<*const vector<u16, allocator<u16>>>,
            1,
            MatcherBaseValuePolicyPtrU16,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableU16 { V_TABLE_U16_VECTOR.p() }
}

impl MatcherBase<*const u8, u8> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const u8, u8>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const u8>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_U8_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_U8_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const u8, u8>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const u8>);
        // NOLINT
        Self::init::<EqMatcher<u8>, MatcherBaseValuePolicy<*const u8, EqMatcher<u8>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_U8_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_U8_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const u8, u8>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_U8_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u8(
        p0: *const Self,
        p1: *const u8,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u8, MatcherBaseValuePolicy<*const u8, EqMatcher<u8>>>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_u8(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<u8>::describe_negation_to_u8(
                MatcherBaseValuePolicy::<*const u8, EqMatcher<u8>>::get::<u8>(m) as *const ComparisonBase<u8>,
                os,
            );
        } else {
            ComparisonBase::<u8>::describe_to_u8(
                MatcherBaseValuePolicy::<*const u8, EqMatcher<u8>>::get::<u8>(m) as *const ComparisonBase<u8>,
                os,
            );
        }
    }

    pub unsafe fn get_describer_impl_by_pointer_u8_matcher_base(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<u8>,
            MatcherBase<*const u8, u8>,
            0,
            MatcherBaseValuePolicy<*const u8, EqMatcher<u8>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u8, u8> { V_TABLE_U8_EQ_MATCHER.p() }
}

impl MatcherBase<*const u32, u32> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const u32, u32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const u32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_U32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_U32_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const u32, u32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const u32>);
        // NOLINT
        Self::init::<EqMatcher<u32>, MatcherBaseValuePolicy<*const u32, EqMatcher<u32>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_U32_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_U32_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const u32, u32>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_u32(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_U32_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u32(
        p0: *const Self,
        p1: *const u32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u32, MatcherBaseValuePolicy<*const u32, EqMatcher<u32>>>(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_u32(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher::<u32>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_u32(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<u32>,
            MatcherBase<*const u32, u32>,
            0,
            MatcherBaseValuePolicy<*const u32, EqMatcher<u32>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u32, u32> {
        V_TABLE_U32_EQ_MATCHER_U32_2.p()
    }
}

impl MatcherBase<*const [u32; 4], [u32; 4]> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const [u32; 4]>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_U32_ARRAY_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const [u32; 4], [u32; 4]>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const [u32; 4]>);
        Self::init::<*const MatcherInterface<*const [u32; 4]>, MatcherBaseValuePolicyPtrU32Array>(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_u32_array(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_U32_ARRAY_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_u32_array(
        m: *const Self,
        value: *const [u32; 4],
        listener: *mut MatchResultListener,
    ) -> bool {
        ElementsAreMatcherImplU32::match_and_explain(
            MatcherBaseValuePolicyPtrU32Array::get::<[u32; 4]>(m) as *const ElementsAreMatcherImplU32,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_u32_array(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const [u32; 4], ElementsAreMatcherImplU32, u32>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_u32_array(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const [u32; 4]>,
            MatcherInterface<*const [u32; 4]>,
            1,
            MatcherBaseValuePolicyPtrU32Array,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const [u32; 4], [u32; 4]> {
        V_TABLE_U32_ARRAY.p()
    }
}

impl MatcherBase<*const usize, usize> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const EqMatcher<u32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_USIZE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const usize, usize>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const usize>);
        // NOLINT
        Self::init_2::<EqMatcher<u32>>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_USIZE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u32(
        p0: *const Self,
        p1: *const usize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u32, MatcherBaseValuePolicy<*const usize, EqMatcher<u32>>>(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_usize_matcher_base(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher::<u32>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_usize_matcher_base(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<u32>,
            MatcherBase<*const usize, usize>,
            0,
            MatcherBaseValuePolicy<*const usize, EqMatcher<u32>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const usize, usize> {
        V_TABLE_U32_EQ_MATCHER_USIZE.p()
    }
}

impl MatcherBase<*const u16, u16> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const u16, u16>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const u16>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_U16_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u16>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_U16_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const u16, u16>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const u16>);
        // NOLINT
        Self::init::<EqMatcher<u16>, MatcherBaseValuePolicy<*const u16, EqMatcher<u16>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_U16_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const u16, u16>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_u16(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_U16_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u16(
        p0: *const Self,
        p1: *const u16,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u16, MatcherBaseValuePolicy<*const u16, EqMatcher<u16>>>(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_u16_matcher_base(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher::<u16>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_u16_matcher_base(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<u16>,
            MatcherBase<*const u16, u16>,
            0,
            MatcherBaseValuePolicy<*const u16, EqMatcher<u16>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u16, u16> {
        V_TABLE_U16_EQ_MATCHER.p()
    }
}

impl MatcherBase<*const Local<Value>, Local<Value>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const Local<Value>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_VALUE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const Local<Value>, Local<Value>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const Local<Value>>);
        Self::init::<*const MatcherInterface<*const Local<Value>>, MatcherBaseValuePolicyPtrValue>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_VALUE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_value(
        m: *const Self,
        value: *const Local<Value>,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherInterface::<*const Local<Value>>::match_and_explain(
            MatcherBaseValuePolicyPtrValue::get::<Local<Value>>(m),
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_value(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_matcher_interface(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_value(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const Local<Value>>,
            MatcherInterface<*const Local<Value>>,
            1,
            MatcherBaseValuePolicyPtrValue,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const Local<Value>, Local<Value>> {
        V_TABLE_VALUE.p()
    }
}

impl MatcherBase<*const SourceLocation, SourceLocation> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_SOURCE_LOCATION_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_SOURCE_LOCATION_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_SOURCE_LOCATION_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const SourceLocation, SourceLocation>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_source_location(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_SOURCE_LOCATION_VTABLE);
        Self::dispose(this);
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

    pub unsafe fn describe_impl_by_pointer_source_location(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_source_location(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*const SourceLocation, SourceLocation>,
            0,
            MatcherBaseValuePolicy<*const SourceLocation, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const SourceLocation, SourceLocation> {
        V_TABLE_ANYTHING_MATCHER_SOURCE_LOCATION.p()
    }
}

impl MatcherBase<*const ConstVector<i32>, ConstVector<i32>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const ConstVector<i32>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_VECTOR_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const ConstVector<i32>, ConstVector<i32>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const ConstVector<i32>>);
        Self::init::<*const MatcherInterface<*const ConstVector<i32>>, MatcherBaseValuePolicyPtrI32Vector_2>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_VECTOR_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_vector(
        m: *const Self,
        value: *const ConstVector<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        <ElementsAreMatcherImpl<*const ConstVector<i32>>>::match_and_explain(
            MatcherBaseValuePolicyPtrI32Vector_2::get::<ConstVector<i32>>(m)
                as *const ElementsAreMatcherImpl<*const ConstVector<i32>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_i32_vector_vector(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const ConstVector<i32>, ElementsAreMatcherImpl<*const ConstVector<i32>>, i32>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_i32_vector_vector(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const ConstVector<i32>>,
            MatcherInterface<*const ConstVector<i32>>,
            1,
            MatcherBaseValuePolicyPtrI32Vector_2,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const ConstVector<i32>, ConstVector<i32>> {
        V_TABLE_I32_VECTOR_2.p()
    }
}

impl MatcherBase<*const Vector<i32>, Vector<i32>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const Vector<i32>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_VECTOR_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const Vector<i32>, Vector<i32>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const Vector<i32>>);
        Self::init::<*const MatcherInterface<*const Vector<i32>>, MatcherBaseValuePolicyPtrI32Vector_3>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_VECTOR_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_i32_vector(
        m: *const Self,
        value: *const Vector<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        <ElementsAreMatcherImpl<*const Vector<i32>>>::match_and_explain(
            MatcherBaseValuePolicyPtrI32Vector_3::get::<Vector<i32>>(m)
                as *const ElementsAreMatcherImpl<*const Vector<i32>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_i32_vector_vector(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const Vector<i32>, ElementsAreMatcherImpl<*const Vector<i32>>, i32>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_i32_vector_vector(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const Vector<i32>>,
            MatcherInterface<*const Vector<i32>>,
            1,
            MatcherBaseValuePolicyPtrI32Vector_3,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const Vector<i32>, Vector<i32>> {
        V_TABLE_I32_VECTOR.p()
    }
}

impl MatcherBase<*const TNode<Context>, TNode<Context>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Context>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_CONTEXT_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TNode<Context>, TNode<Context>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Context>>);
        Self::init::<*const MatcherInterface<*const TNode<Context>>, MatcherBaseValuePolicyPtrContext>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_CONTEXT_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_context(
        m: *const Self,
        value: *const TNode<Context>,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherCastImplImpl::<*const TNode<Context>, Matcher<*mut Node>>::match_and_explain(
            MatcherBaseValuePolicyPtrContext::get::<TNode<Context>>(m)
                as *const MatcherCastImplImpl<*const TNode<Context>, Matcher<*mut Node>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_context(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const TNode<Context>, MatcherCastImplImpl<*const TNode<Context>, Matcher<*mut Node>>, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_context(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const TNode<Context>>,
            MatcherInterface<*const TNode<Context>>,
            1,
            MatcherBaseValuePolicyPtrContext,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<Context>, TNode<Context>> {
        V_TABLE_CONTEXT_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<*const TNode<Int32T>, TNode<Int32T>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Int32T>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_INT32_T_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TNode<Int32T>, TNode<Int32T>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Int32T>>);
        Self::init::<*const MatcherInterface<*const TNode<Int32T>>, MatcherBaseValuePolicyPtrInt32T>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_int32_t(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_INT32_T_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_int32_t(
        m: *const Self,
        value: *const TNode<Int32T>,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherCastImplImpl::<*const TNode<Int32T>, Matcher<*mut Node>>::match_and_explain(
            MatcherBaseValuePolicyPtrInt32T::get::<TNode<Int32T>>(m)
                as *const MatcherCastImplImpl<*const TNode<Int32T>, Matcher<*mut Node>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_int32_t(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const TNode<Int32T>, MatcherCastImplImpl<*const TNode<Int32T>, Matcher<*mut Node>>, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_int32_t(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const TNode<Int32T>>,
            MatcherInterface<*const TNode<Int32T>>,
            1,
            MatcherBaseValuePolicyPtrInt32T,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<Int32T>, TNode<Int32T>> {
        V_TABLE_INT32_T.p()
    }
}

impl MatcherBase<*const TNode<IntPtrT>, TNode<IntPtrT>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<IntPtrT>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_INT_PTR_T_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TNode<IntPtrT>, TNode<IntPtrT>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<IntPtrT>>);
        Self::init::<*const MatcherInterface<*const TNode<IntPtrT>>, MatcherBaseValuePolicyPtrIntPtrT>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_int_ptr_t(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_INT_PTR_T_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_int_ptr_t(
        m: *const Self,
        value: *const TNode<IntPtrT>,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherCastImplImpl::<*const TNode<IntPtrT>, Matcher<*mut Node>>::match_and_explain(
            MatcherBaseValuePolicyPtrIntPtrT::get::<TNode<IntPtrT>>(m)
                as *const MatcherCastImplImpl<*const TNode<IntPtrT>, Matcher<*mut Node>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_int_ptr_t(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const TNode<IntPtrT>, MatcherCastImplImpl<*const TNode<IntPtrT>, Matcher<*mut Node>>, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_int_ptr_t(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const TNode<IntPtrT>>,
            MatcherInterface<*const TNode<IntPtrT>>,
            1,
            MatcherBaseValuePolicyPtrIntPtrT,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<IntPtrT>, TNode<IntPtrT>> {
        V_TABLE_INT_PTR_T_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<*const TNode<Object>, TNode<Object>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Object>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_OBJECT_T_NODE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TNode<Object>, TNode<Object>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Object>>);
        Self::init::<*const MatcherInterface<*const TNode<Object>>, MatcherBaseValuePolicyPtrObject>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_object_t_node(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_OBJECT_T_NODE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_object(
        m: *const Self,
        value: *const TNode<Object>,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherCastImplImpl::<*const TNode<Object>, Matcher<*mut Node>>::match_and_explain(
            MatcherBaseValuePolicyPtrObject::get::<TNode<Object>>(m)
                as *const MatcherCastImplImpl<*const TNode<Object>, Matcher<*mut Node>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_object(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const TNode<Object>, MatcherCastImplImpl<*const TNode<Object>, Matcher<*mut Node>>, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_object(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const TNode<Object>>,
            MatcherInterface<*const TNode<Object>>,
            1,
            MatcherBaseValuePolicyPtrObject,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<Object>, TNode<Object>> {
        V_TABLE_OBJECT_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<*const TNode<Smi>, TNode<Smi>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Smi>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_SMI_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TNode<Smi>, TNode<Smi>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Smi>>);
        Self::init::<*const MatcherInterface<*const TNode<Smi>>, MatcherBaseValuePolicyPtrSmi>(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_smi(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_SMI_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_smi(
        m: *const Self,
        value: *const TNode<Smi>,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherCastImplImpl::<*const TNode<Smi>, Matcher<*mut Node>>::match_and_explain(
            MatcherBaseValuePolicyPtrSmi::get::<TNode<Smi>>(m)
                as *const MatcherCastImplImpl<*const TNode<Smi>, Matcher<*mut Node>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_smi(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const TNode<Smi>, MatcherCastImplImpl<*const TNode<Smi>, Matcher<*mut Node>>, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_smi(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const TNode<Smi>>,
            MatcherInterface<*const TNode<Smi>>,
            1,
            MatcherBaseValuePolicyPtrSmi,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<Smi>, TNode<Smi>> {
        V_TABLE_SMI.p()
    }
}

impl MatcherBase<*const TNode<Uint32T>, TNode<Uint32T>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<Uint32T>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_UINT32_T_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TNode<Uint32T>, TNode<Uint32T>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<Uint32T>>);
        Self::init::<*const MatcherInterface<*const TNode<Uint32T>>, MatcherBaseValuePolicyPtrUint32T>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_uint32_t(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_UINT32_T_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_uint32_t(
        m: *const Self,
        value: *const TNode<Uint32T>,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherCastImplImpl::<*const TNode<Uint32T>, Matcher<*mut Node>>::match_and_explain(
            MatcherBaseValuePolicyPtrUint32T::get::<TNode<Uint32T>>(m)
                as *const MatcherCastImplImpl<*const TNode<Uint32T>, Matcher<*mut Node>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_uint32_t(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const TNode<Uint32T>, MatcherCastImplImpl<*const TNode<Uint32T>, Matcher<*mut Node>>, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_uint32_t(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const TNode<Uint32T>>,
            MatcherInterface<*const TNode<Uint32T>>,
            1,
            MatcherBaseValuePolicyPtrUint32T,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<Uint32T>, TNode<Uint32T>> {
        V_TABLE_UINT32_T_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<*const TNode<UintPtrT>, TNode<UintPtrT>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const TNode<UintPtrT>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_UINT_PTR_T_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TNode<UintPtrT>, TNode<UintPtrT>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TNode<UintPtrT>>);
        Self::init::<*const MatcherInterface<*const TNode<UintPtrT>>, MatcherBaseValuePolicyPtrUintPtrT>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_uint_ptr_t(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_UINT_PTR_T_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_uint_ptr_t(
        m: *const Self,
        value: *const TNode<UintPtrT>,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherCastImplImpl::<*const TNode<UintPtrT>, Matcher<*mut Node>>::match_and_explain(
            MatcherBaseValuePolicyPtrUintPtrT::get::<TNode<UintPtrT>>(m)
                as *const MatcherCastImplImpl<*const TNode<UintPtrT>, Matcher<*mut Node>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_uint_ptr_t(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const TNode<UintPtrT>, MatcherCastImplImpl<*const TNode<UintPtrT>, Matcher<*mut Node>>, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_uint_ptr_t(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const TNode<UintPtrT>>,
            MatcherInterface<*const TNode<UintPtrT>>,
            1,
            MatcherBaseValuePolicyPtrUintPtrT,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<UintPtrT>, TNode<UintPtrT>> {
        V_TABLE_UINT_PTR_T.p()
    }
}

impl MatcherBase<*const TryAbortResult, TryAbortResult> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const TryAbortResult>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_TRY_ABORT_RESULT_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const TryAbortResult>);
        Self::init::<
            *const MatcherInterface<*const TryAbortResult>,
            MatcherBaseValuePolicyPtr<*const TryAbortResult, *const MatcherInterface<*const TryAbortResult>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const EqMatcher<TryAbortResult>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_TRY_ABORT_RESULT_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_TRY_ABORT_RESULT_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_try_abort_result(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_TRY_ABORT_RESULT_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_try_abort_result(
        p0: *const Self,
        p1: *const TryAbortResult,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<
            TryAbortResult,
            MatcherBaseValuePolicy<*const TryAbortResult, EqMatcher<TryAbortResult>>,
        >(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_try_abort_result(
        m: *const Self,
        value: *const TryAbortResult,
        listener: *mut MatchResultListener,
    ) -> bool {
        <AnyOfMatcherImpl<*const TryAbortResult>>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const TryAbortResult, *const MatcherInterface<*const TryAbortResult>>::get::<
                TryAbortResult,
            >(m) as *const AnyOfMatcherImpl<*const TryAbortResult>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_try_abort_result(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const TryAbortResult, AnyOfMatcherImpl<*const TryAbortResult>, ()>(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_try_abort_result_eq_matcher(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_eq_matcher_2(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_try_abort_result(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const TryAbortResult>,
            MatcherInterface<*const TryAbortResult>,
            1,
            MatcherBaseValuePolicyPtr<*const TryAbortResult, *const MatcherInterface<*const TryAbortResult>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_try_abort_result_eq_matcher(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<TryAbortResult>,
            MatcherBase<*const TryAbortResult, TryAbortResult>,
            0,
            MatcherBaseValuePolicy<*const TryAbortResult, EqMatcher<TryAbortResult>>,
        >(m)
    }
}

impl MatcherBase<*const BasicBlockVector, BasicBlockVector> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const BasicBlockVector>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_BASIC_BLOCK_VECTOR_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const BasicBlockVector, BasicBlockVector>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const BasicBlockVector>);
        Self::init::<
            *const MatcherInterface<*const BasicBlockVector>,
            MatcherBaseValuePolicyPtr<*const BasicBlockVector, *const MatcherInterface<*const BasicBlockVector>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_basic_block_vector(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_BASIC_BLOCK_VECTOR_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_basic_block_vector(
        m: *const Self,
        value: *const BasicBlockVector,
        listener: *mut MatchResultListener,
    ) -> bool {
        ElementsAreMatcherImpl::<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>>::match_and_explain_2(MatcherBaseValuePolicyPtr::<*const BasicBlockVector, *const MatcherInterface<*const BasicBlockVector>>::get::<BasicBlockVector>(m) as *const ElementsAreMatcherImpl<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>>, value, listener)
    }

    pub unsafe fn describe_impl_by_pointer_basic_block_vector(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<
            *const BasicBlockVector,
            ElementsAreMatcherImpl<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
            *mut BasicBlock,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_basic_block_vector(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const BasicBlockVector>,
            MatcherInterface<*const BasicBlockVector>,
            1,
            MatcherBaseValuePolicyPtr<*const BasicBlockVector, *const MatcherInterface<*const BasicBlockVector>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const BasicBlockVector, BasicBlockVector> {
        V_TABLE_BASIC_BLOCK_VECTOR.p()
    }
}

impl MatcherBase<*const NodeVector, NodeVector> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const NodeVector>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_VECTOR_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const NodeVector, NodeVector>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const NodeVector>);
        Self::init::<
            *const MatcherInterface<*const NodeVector>,
            MatcherBaseValuePolicyPtr<*const NodeVector, *const MatcherInterface<*const NodeVector>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_node_vector(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_VECTOR_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node_vector(
        m: *const Self,
        value: *const NodeVector,
        listener: *mut MatchResultListener,
    ) -> bool {
        ContainsMatcherImpl::<*const NodeVector>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const NodeVector, *const MatcherInterface<*const NodeVector>>::get::<NodeVector>(
                m,
            ) as *const ContainsMatcherImpl<*const NodeVector>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_node_vector(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const NodeVector, ContainsMatcherImpl<*const NodeVector>, ()>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_vector(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const NodeVector>,
            MatcherInterface<*const NodeVector>,
            1,
            MatcherBaseValuePolicyPtr<*const NodeVector, *const MatcherInterface<*const NodeVector>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeVector, NodeVector> {
        V_TABLE_NODE_VECTOR.p()
    }
}

impl MatcherBase<*const BasicBlock, BasicBlock> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const BasicBlock>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_BASIC_BLOCK_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const BasicBlock, BasicBlock>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const BasicBlock>);
        Self::init::<
            *const MatcherInterface<*const BasicBlock>,
            MatcherBaseValuePolicyPtr<*const BasicBlock, *const MatcherInterface<*const BasicBlock>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_basic_block(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_BASIC_BLOCK_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_basic_block(
        m: *const Self,
        value: *const BasicBlock,
        listener: *mut MatchResultListener,
    ) -> bool {
        ElementsAreMatcherImpl::<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>::match_and_explain_2(
            MatcherBaseValuePolicyPtr::<*const BasicBlock, *const MatcherInterface<*const BasicBlock>>::get::<BasicBlock>(
                m,
            ) as *const ElementsAreMatcherImpl<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_basic_block(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<
            *const BasicBlock,
            ElementsAreMatcherImpl<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>,
            *mut Node,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_basic_block(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const BasicBlock>,
            MatcherInterface<*const BasicBlock>,
            1,
            MatcherBaseValuePolicyPtr<*const BasicBlock, *const MatcherInterface<*const BasicBlock>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const BasicBlock, BasicBlock> {
        V_TABLE_BASIC_BLOCK_MATCHER_INTERFACE.p()
    }
}

impl MatcherBase<*const CallDescriptor> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_CALL_DESCRIPTOR_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_CALL_DESCRIPTOR_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_call_descriptor(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_CALL_DESCRIPTOR_VTABLE);
        Self::dispose(this);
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

    pub unsafe fn describe_impl_by_pointer_call_descriptor(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_call_descriptor(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*const CallDescriptor>,
            0,
            MatcherBaseValuePolicy<*const CallDescriptor, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const CallDescriptor> {
        V_TABLE_ANYTHING_MATCHER_CALL_DESCRIPTOR.p()
    }
}

impl MatcherBase<*const NodeInputs, NodeInputs> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const NodeInputs>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_INPUTS_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const NodeInputs, NodeInputs>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const NodeInputs>);
        Self::init::<
            *const MatcherInterface<*const NodeInputs>,
            MatcherBaseValuePolicyPtr<*const NodeInputs, *const MatcherInterface<*const NodeInputs>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_node_inputs(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_INPUTS_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node_inputs(
        m: *const Self,
        value: *const NodeInputs,
        listener: *mut MatchResultListener,
    ) -> bool {
        ElementsAreMatcherImpl::<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const NodeInputs, *const MatcherInterface<*const NodeInputs>>::get::<NodeInputs>(
                m,
            ) as *const ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_node_inputs(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<
            *const NodeInputs,
            ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>,
            *mut Node,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_inputs(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const NodeInputs>,
            MatcherInterface<*const NodeInputs>,
            1,
            MatcherBaseValuePolicyPtr<*const NodeInputs, *const MatcherInterface<*const NodeInputs>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeInputs, NodeInputs> {
        V_TABLE_NODE_INPUTS.p()
    }
}

impl MatcherBase<*const NodeUses, NodeUses> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const NodeUses>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_USES_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const NodeUses, NodeUses>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const NodeUses>);
        Self::init::<
            *const MatcherInterface<*const NodeUses>,
            MatcherBaseValuePolicyPtr<*const NodeUses, *const MatcherInterface<*const NodeUses>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_node_uses(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_USES_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node_uses(
        m: *const Self,
        value: *const NodeUses,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherInterface::<*const NodeUses>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const NodeUses, *const MatcherInterface<*const NodeUses>>::get::<NodeUses>(m),
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_node_uses(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_matcher_interface(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_uses(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const NodeUses>,
            MatcherInterface<*const NodeUses>,
            1,
            MatcherBaseValuePolicyPtr<*const NodeUses, *const MatcherInterface<*const NodeUses>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeUses, NodeUses> {
        V_TABLE_NODE_USES.p()
    }
}

impl MatcherBaseU32 {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const BitMask<u32, 16>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_U32_BIT_MASK_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableU32>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const BitMask<u32, 16>>);
        Self::init::<*const MatcherInterface<*const BitMask<u32, 16>>, MatcherBaseValuePolicyPtrU32BitMask>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_u32_bit_mask(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_U32_BIT_MASK_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_u32_bit_mask(
        m: *const Self,
        value: *const BitMask<u32, 16>,
        listener: *mut MatchResultListener,
    ) -> bool {
        <ElementsAreMatcherImpl<*const BitMask<u32, 16>>>::match_and_explain(
            MatcherBaseValuePolicyPtrU32BitMask::get::<BitMask<u32, 16>>(m)
                as *const ElementsAreMatcherImpl<*const BitMask<u32, 16>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_u32_bit_mask(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const BitMask<u32, 16>, ElementsAreMatcherImpl<*const BitMask<u32, 16>>, i32>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_u32_bit_mask(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const BitMask<u32, 16>>,
            MatcherInterface<*const BitMask<u32, 16>>,
            1,
            MatcherBaseValuePolicyPtrU32BitMask,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableU32 { V_TABLE_U32_BIT_MASK.p() }
}

impl MatcherBaseUsize {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const BitMask<usize, 8, 3>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_USIZE_BIT_MASK_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTableUsize>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const BitMask<usize, 8, 3>>);
        Self::init::<*const MatcherInterface<*const BitMask<usize, 8, 3>>, MatcherBaseValuePolicyPtrUsize>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn destroy_usize_bit_mask(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_USIZE_BIT_MASK_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_usize(
        m: *const Self,
        value: *const BitMask<usize, 8, 3>,
        listener: *mut MatchResultListener,
    ) -> bool {
        <ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>>::match_and_explain(
            MatcherBaseValuePolicyPtrUsize::get::<BitMask<usize, 8, 3>>(m)
                as *const ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_usize_bit_mask(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const BitMask<usize, 8, 3>, ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>, i32>(
            m, os, negation,
        )
    }

    pub unsafe fn get_describer_impl_by_pointer_usize_bit_mask(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const BitMask<usize, 8, 3>>,
            MatcherInterface<*const BitMask<usize, 8, 3>>,
            1,
            MatcherBaseValuePolicyPtrUsize,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUsize { V_TABLE_USIZE_BIT_MASK.p() }
}

impl MatcherBase<*const Status, Status> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const Status>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STATUS_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const Status, Status>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const Status>);
        Self::init::<
            *const MatcherInterface<*const Status>,
            MatcherBaseValuePolicyPtr<*const Status, *const MatcherInterface<*const Status>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn destroy_status(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STATUS_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_status(
        m: *const Self,
        value: *const Status,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherCastImplImpl::<*const Status, Matcher<Status>>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const Status, *const MatcherInterface<*const Status>>::get::<Status>(m)
                as *const MatcherCastImplImpl<*const Status, Matcher<Status>>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_status(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const Status, MatcherCastImplImpl<*const Status, Matcher<Status>>, ()>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_status(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const Status>,
            MatcherInterface<*const Status>,
            1,
            MatcherBaseValuePolicyPtr<*const Status, *const MatcherInterface<*const Status>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const Status, Status> {
        V_TABLE_STATUS_2.p()
    }
}

impl MatcherBase<EmbedderStackState> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_2_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_embedder_stack_state(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_EMBEDDER_STACK_STATE_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<GCConfig> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const GCConfig>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<GCConfig>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<GCConfig>);
        Self::init::<
            *const MatcherInterface<*const GCConfig>,
            MatcherBaseValuePolicyPtr<GCConfig, *const MatcherInterface<*const GCConfig>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<GCConfig>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_gc_config(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_GC_CONFIG_VTABLE);
        Self::dispose(this);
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
        PolymorphicMatcherMonomorphicImpl::<FieldMatcher, *const GCConfig>::match_and_explain(
            MatcherBaseValuePolicyPtr::<GCConfig, *const MatcherInterface<*const GCConfig>>::get::<GCConfig>(m)
                as *const PolymorphicMatcherMonomorphicImpl<FieldMatcher, *const GCConfig>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_gc_config_matcher_base(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const GCConfig, PolymorphicMatcherMonomorphicImpl<FieldMatcher, *const GCConfig>, ()>(
            m, os, negation,
        )
    }

    pub unsafe fn describe_impl_by_pointer_gc_config_matcher_base_anything_matcher(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_gc_config_matcher_base(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const GCConfig>,
            MatcherInterface<*const GCConfig>,
            1,
            MatcherBaseValuePolicyPtr<GCConfig, *const MatcherInterface<*const GCConfig>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_gc_config_matcher_base_anything_matcher(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<GCConfig>,
            0,
            MatcherBaseValuePolicy<GCConfig, AnythingMatcher>,
        >(m)
    }
}

impl MatcherBase<f64> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<f64>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<f64>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_F64_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<f64>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_F64_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<f64>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<f64>);
        // NOLINT
        Self::init::<EqMatcher<f64>, MatcherBaseValuePolicy<f64, EqMatcher<f64>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_F64_2_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_F64_2_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<f64>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_f64(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_F64_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_f64(
        p0: *const Self,
        p1: *const f64,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<f64, MatcherBaseValuePolicy<f64, EqMatcher<f64>>>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_f64(
        m: *const Self,
        value: *const f64,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherInterface::<*const f64>::match_and_explain(
            MatcherBaseValuePolicyPtr::<f64, *const MatcherInterface<*const f64>>::get::<f64>(m),
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_f64_2(
        m: *const Self,
        value: f64,
        listener: *mut MatchResultListener,
    ) -> bool {
        FloatingEqMatcherImpl::<f64>::match_and_explain(
            MatcherBaseValuePolicyPtr::<f64, *const MatcherInterface<f64>>::get::<f64>(m)
                as *const FloatingEqMatcherImpl<f64>,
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

    pub unsafe fn describe_impl_by_pointer_f64(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_matcher_interface(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_f64_2(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<f64, FloatingEqMatcherImpl<f64>, ()>(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_f64_eq_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<f64>,
            MatcherBaseValuePolicy<f64, EqMatcher<f64>>,
            EqMatcher<f64>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_f64(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const f64>,
            MatcherInterface<*const f64>,
            1,
            MatcherBaseValuePolicyPtr<f64, *const MatcherInterface<*const f64>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_f64_2(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<f64>,
            MatcherInterface<f64>,
            1,
            MatcherBaseValuePolicyPtr<f64, *const MatcherInterface<f64>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_f64_eq_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<EqMatcher<f64>, MatcherBase<f64>, 0, MatcherBaseValuePolicy<f64, EqMatcher<f64>>>(m)
    }
}

impl MatcherBase<f32> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<f32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<f32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_F32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const f32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_F32_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<f32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<f32>);
        Self::init::<
            *const MatcherInterface<*const f32>,
            MatcherBaseValuePolicyPtr<f32, *const MatcherInterface<*const f32>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<f32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_F32_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<f32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<f32>);
        // NOLINT
        Self::init::<EqMatcher<f32>, MatcherBaseValuePolicy<f32, EqMatcher<f32>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_F32_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_f32(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_F32_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_f32(
        p0: *const Self,
        p1: *const f32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<f32, MatcherBaseValuePolicy<f32, EqMatcher<f32>>>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_f32(
        m: *const Self,
        value: *const f32,
        listener: *mut MatchResultListener,
    ) -> bool {
        BitEqMatcherPGmockImpl::<f32, f32>::match_and_explain(
            MatcherBaseValuePolicyPtr::<f32, *const MatcherInterface<*const f32>>::get::<f32>(m)
                as *const BitEqMatcherPGmockImpl<f32, f32>,
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_f32(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl::<*const f32, BitEqMatcherPGmockImpl<f32, f32>, ()>(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_f32_eq_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<f32>,
            MatcherBaseValuePolicy<f32, EqMatcher<f32>>,
            EqMatcher<f32>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_f32(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const f32>,
            MatcherInterface<*const f32>,
            1,
            MatcherBaseValuePolicyPtr<f32, *const MatcherInterface<*const f32>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_f32_eq_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<EqMatcher<f32>, MatcherBase<f32>, 0, MatcherBaseValuePolicy<f32, EqMatcher<f32>>>(m)
    }
}

impl MatcherBase<i32> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<i32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<i32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_I32_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<i32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<i32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<i32>);
        // NOLINT
        Self::init::<EqMatcher<i32>, MatcherBaseValuePolicy<i32, EqMatcher<i32>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_I32_2_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_I32_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_i32(
        p0: *const Self,
        p1: *const i32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<i32, MatcherBaseValuePolicy<i32, EqMatcher<i32>>>(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_i32_eq_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher::<i32>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_i32_eq_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<EqMatcher<i32>, MatcherBase<i32>, 0, MatcherBaseValuePolicy<i32, EqMatcher<i32>>>(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<i32> { V_TABLE_I32_EQ_MATCHER.p() }
}

impl MatcherBase<isize> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<isize>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<isize>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_ISIZE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<isize>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISIZE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<isize>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<isize>);
        // NOLINT
        Self::init::<EqMatcher<isize>, MatcherBaseValuePolicy<isize, EqMatcher<isize>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_ISIZE_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_isize(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISIZE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_isize(
        p0: *const Self,
        p1: *const isize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<isize, MatcherBaseValuePolicy<isize, EqMatcher<isize>>>(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_isize(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher::<isize>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_isize(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<isize>,
            MatcherBase<isize>,
            0,
            MatcherBaseValuePolicy<isize, EqMatcher<isize>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<isize> { V_TABLE_ISIZE.p() }
}

impl MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_IDLE_TASK_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_idle_task(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_IDLE_TASK_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<unique_ptr<Task, default_delete<Task>>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_TASK_TASK_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<unique_ptr<Task, default_delete<Task>>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<unique_ptr<Task, default_delete<Task>>>);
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
        this.base.vptr = rt::table!(MATCHER_BASE_TASK_TASK_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_TASK_TASK_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<unique_ptr<Task, default_delete<Task>>>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_TASK_TASK_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_task(
        m: *const Self,
        value: *const unique_ptr<Task, default_delete<Task>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicyTask::get::<unique_ptr<Task, default_delete<Task>>>(m))
            .match_and_explain::<*const unique_ptr<Task, default_delete<Task>>>(
                value,
                MatchResultListener::stream(listener),
            )
    }

    pub unsafe fn describe_impl_by_pointer_task_matcher_base_anything_matcher(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_task_matcher_base_anything_matcher(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<unique_ptr<Task, default_delete<Task>>>,
            0,
            MatcherBaseValuePolicyTask,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<unique_ptr<Task, default_delete<Task>>> {
        V_TABLE_ANYTHING_MATCHER_TASK.p()
    }
}

impl MatcherBase<u32> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<u32>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<u32>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_U32_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u32>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_U32_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<u32>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<u32>);
        // NOLINT
        Self::init::<EqMatcher<u32>, MatcherBaseValuePolicy<u32, EqMatcher<u32>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_U32_2_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_U32_2_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<u32>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_u32(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_U32_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_u32(
        p0: *const Self,
        p1: *const u32,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<u32, MatcherBaseValuePolicy<u32, EqMatcher<u32>>>(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_u32(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher::<u32>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_u32(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<EqMatcher<u32>, MatcherBase<u32>, 0, MatcherBaseValuePolicy<u32, EqMatcher<u32>>>(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<u32> { V_TABLE_U32_EQ_MATCHER_U32.p() }
}

impl MatcherBase<usize> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<usize>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<usize>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_USIZE_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<usize>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_USIZE_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<usize>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<usize>);
        // NOLINT
        Self::init::<EqMatcher<usize>, MatcherBaseValuePolicy<usize, EqMatcher<usize>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_USIZE_2_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_USIZE_2_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<usize>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_USIZE_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_usize(
        p0: *const Self,
        p1: *const usize,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<usize, MatcherBaseValuePolicy<usize, EqMatcher<usize>>>(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_usize_matcher_base_usize(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher::<usize>(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_usize_matcher_base_usize(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<usize>,
            MatcherBase<usize>,
            0,
            MatcherBaseValuePolicy<usize, EqMatcher<usize>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<usize> { V_TABLE_USIZE_EQ_MATCHER.p() }
}

impl MatcherBase<*mut Isolate> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*mut Isolate>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*mut Isolate>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_ISOLATE_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_ISOLATE_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_ISOLATE_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*mut Isolate>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_isolate(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_isolate(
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
        Self::match_and_explain_impl::<*mut Isolate, MatcherBaseValuePolicy<*mut Isolate, EqMatcher<*mut Isolate>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn describe_impl_by_pointer_isolate_matcher_base(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_isolate_matcher_base_isolate(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_value_policy::<
            ComparisonBase<*mut Isolate>,
            MatcherBaseValuePolicy<*mut Isolate, EqMatcher<*mut Isolate>>,
            EqMatcher<*mut Isolate>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_isolate_matcher_base(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*mut Isolate>,
            0,
            MatcherBaseValuePolicy<*mut Isolate, AnythingMatcher>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_isolate_matcher_base_isolate(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<*mut Isolate>,
            MatcherBase<*mut Isolate>,
            0,
            MatcherBaseValuePolicy<*mut Isolate, EqMatcher<*mut Isolate>>,
        >(m)
    }
}

impl MatcherBase<Local<v8_object::Object>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_OBJECT_LOCAL_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_OBJECT_LOCAL_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_OBJECT_LOCAL_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<Local<v8_object::Object>>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_object_local(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_OBJECT_LOCAL_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_object(
        m: *const Self,
        value: *const Local<v8_object::Object>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*MatcherBaseValuePolicy::<Local<v8_object::Object>, AnythingMatcher>::get::<Local<v8_object::Object>>(m))
            .match_and_explain::<*const Local<v8_object::Object>>(value, MatchResultListener::stream(listener))
    }

    pub unsafe fn describe_impl_by_pointer_object_local(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_object_local(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<Local<v8_object::Object>>,
            0,
            MatcherBaseValuePolicy<Local<v8_object::Object>, AnythingMatcher>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Local<v8_object::Object>> {
        V_TABLE_ANYTHING_MATCHER_OBJECT.p()
    }
}

impl MatcherBase<Local<SharedArrayBuffer>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<Local<SharedArrayBuffer>>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Local<SharedArrayBuffer>>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<Local<SharedArrayBuffer>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<Local<SharedArrayBuffer>>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_shared_array_buffer(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_shared_array_buffer(
        m: *const Self,
        value: *const Local<SharedArrayBuffer>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<Local<SharedArrayBuffer>>::match_and_explain(
            MatcherBaseValuePolicySharedArrayBuffer::get::<Local<SharedArrayBuffer>>(m)
                as *const ComparisonBase<Local<SharedArrayBuffer>>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn describe_impl_by_pointer_shared_array_buffer(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_eq_matcher_2(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_shared_array_buffer(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<Local<SharedArrayBuffer>>,
            MatcherBase<Local<SharedArrayBuffer>>,
            0,
            MatcherBaseValuePolicySharedArrayBuffer,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Local<SharedArrayBuffer>> {
        V_TABLE_SHARED_ARRAY_BUFFER.p()
    }
}

impl MatcherBase<FunctionRef<unsafe fn(usize) -> bool>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_FN_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_FN_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<ExternalReference> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<ExternalReference>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<ExternalReference>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<ExternalReference>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<ExternalReference>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<ExternalReference>);
        // NOLINT
        Self::init::<
            EqMatcher<ExternalReference>,
            MatcherBaseValuePolicy<ExternalReference, EqMatcher<ExternalReference>>,
        >(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_external_reference(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_external_reference(
        m: *const Self,
        value: ExternalReference,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<ExternalReference>::match_and_explain(
            MatcherBaseValuePolicy::<ExternalReference, EqMatcher<ExternalReference>>::get::<ExternalReference>(m)
                as *const ComparisonBase<ExternalReference>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn match_and_explain_impl_plain_external_reference(
        p0: *const Self,
        p1: *const ExternalReference,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_external_reference(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_external_reference(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<ExternalReference>,
            MatcherBaseValuePolicy<ExternalReference, EqMatcher<ExternalReference>>,
            EqMatcher<ExternalReference>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_external_reference(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<ExternalReference>,
            MatcherBase<ExternalReference>,
            0,
            MatcherBaseValuePolicy<ExternalReference, EqMatcher<ExternalReference>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<ExternalReference> {
        V_TABLE_EXTERNAL_REFERENCE.p()
    }
}

impl MatcherBase<Handle<HeapObject>> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<Handle<HeapObject>>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<Handle<HeapObject>>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_HEAP_OBJECT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<Handle<HeapObject>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_HEAP_OBJECT_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<Handle<HeapObject>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<Handle<HeapObject>>);
        // NOLINT
        Self::init::<EqMatcher<Handle<HeapObject>>, MatcherBaseValuePolicyHeapObject>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_HEAP_OBJECT_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_heap_object(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_HEAP_OBJECT_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_heap_object_handle(
        p0: *const Self,
        p1: *const Handle<HeapObject>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<Handle<HeapObject>, MatcherBaseValuePolicyHeapObject>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_heap_object(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<Handle<HeapObject>>::describe_negation_to_heap_object(
                MatcherBaseValuePolicyHeapObject::get::<Handle<HeapObject>>(m)
                    as *const ComparisonBase<Handle<HeapObject>>,
                os,
            );
        } else {
            ComparisonBase::<Handle<HeapObject>>::describe_to_heap_object(
                MatcherBaseValuePolicyHeapObject::get::<Handle<HeapObject>>(m)
                    as *const ComparisonBase<Handle<HeapObject>>,
                os,
            );
        }
    }

    pub unsafe fn get_describer_impl_by_pointer_heap_object(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<Handle<HeapObject>>,
            MatcherBase<Handle<HeapObject>>,
            0,
            MatcherBaseValuePolicyHeapObject,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Handle<HeapObject>> {
        V_TABLE_HEAP_OBJECT_HANDLE.p()
    }
}

impl MatcherBase<MachineRepresentation> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<MachineRepresentation>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<MachineRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<MachineRepresentation>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<MachineRepresentation>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<MachineRepresentation>);
        // NOLINT
        Self::init::<
            EqMatcher<MachineRepresentation>,
            MatcherBaseValuePolicy<MachineRepresentation, EqMatcher<MachineRepresentation>>,
        >(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_machine_representation(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_machine_representation(
        p0: *const Self,
        p1: *const MachineRepresentation,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<
            MachineRepresentation,
            MatcherBaseValuePolicy<MachineRepresentation, EqMatcher<MachineRepresentation>>,
        >(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_machine_representation(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<MachineRepresentation>,
            MatcherBaseValuePolicy<MachineRepresentation, EqMatcher<MachineRepresentation>>,
            EqMatcher<MachineRepresentation>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_machine_representation(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<MachineRepresentation>,
            MatcherBase<MachineRepresentation>,
            0,
            MatcherBaseValuePolicy<MachineRepresentation, EqMatcher<MachineRepresentation>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<MachineRepresentation> {
        V_TABLE_MACHINE_REPRESENTATION.p()
    }
}

impl MatcherBase<MachineType> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<MachineType>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<MachineType>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_MACHINE_TYPE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<MachineType>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_MACHINE_TYPE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<MachineType>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<MachineType>);
        // NOLINT
        Self::init::<EqMatcher<MachineType>, MatcherBaseValuePolicy<MachineType, EqMatcher<MachineType>>>(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_MACHINE_TYPE_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_machine_type(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_MACHINE_TYPE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_machine_type(
        p0: *const Self,
        p1: *const MachineType,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<MachineType, MatcherBaseValuePolicy<MachineType, EqMatcher<MachineType>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn describe_impl_by_pointer_machine_type(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<MachineType>,
            MatcherBaseValuePolicy<MachineType, EqMatcher<MachineType>>,
            EqMatcher<MachineType>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_machine_type(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<MachineType>,
            MatcherBase<MachineType>,
            0,
            MatcherBaseValuePolicy<MachineType, EqMatcher<MachineType>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<MachineType> { V_TABLE_MACHINE_TYPE.p() }
}

impl MatcherBase<*const *mut BasicBlock, *mut BasicBlock> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const *mut BasicBlock>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<*mut BasicBlock>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const *mut BasicBlock>);
        // NOLINT
        Self::init::<
            EqMatcher<*mut BasicBlock>,
            MatcherBaseValuePolicy<*const *mut BasicBlock, EqMatcher<*mut BasicBlock>>,
        >(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_block_ptr(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_basic_block(
        p0: *const Self,
        p1: *const *mut BasicBlock,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<
            *mut BasicBlock,
            MatcherBaseValuePolicy<*const *mut BasicBlock, EqMatcher<*mut BasicBlock>>,
        >(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_basic_block_ptr(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<*mut BasicBlock>,
            MatcherBaseValuePolicy<*const *mut BasicBlock, EqMatcher<*mut BasicBlock>>,
            EqMatcher<*mut BasicBlock>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_basic_block_ptr(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<*mut BasicBlock>,
            MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
            0,
            MatcherBaseValuePolicy<*const *mut BasicBlock, EqMatcher<*mut BasicBlock>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock> {
        V_TABLE_BASIC_BLOCK_PTR.p()
    }
}

impl MatcherBase<ContextAccess> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_CONTEXT_ACCESS_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_context_access(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_CONTEXT_ACCESS_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<ElementAccess> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_ELEMENT_ACCESS_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_element_access(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_ELEMENT_ACCESS_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<FieldAccess> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<FieldAccess>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<FieldAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_FIELD_ACCESS_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<FieldAccess>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_FIELD_ACCESS_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_FIELD_ACCESS_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_field_access(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_FIELD_ACCESS_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_field_access(
        m: *const Self,
        value: *const FieldAccess,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<FieldAccess>::match_and_explain(
            MatcherBaseValuePolicyEqMatcher::<FieldAccess, EqMatcher<FieldAccess>>::get::<FieldAccess>(m)
                as *const ComparisonBase<FieldAccess>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn describe_impl_field_access(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<FieldAccess>::describe_negation_to_field_access(
                MatcherBaseValuePolicyEqMatcher::<FieldAccess, EqMatcher<FieldAccess>>::get::<FieldAccess>(m)
                    as *const ComparisonBase<FieldAccess>,
                os,
            );
        } else {
            ComparisonBase::<FieldAccess>::describe_to_field_access(
                MatcherBaseValuePolicyEqMatcher::<FieldAccess, EqMatcher<FieldAccess>>::get::<FieldAccess>(m)
                    as *const ComparisonBase<FieldAccess>,
                os,
            );
        }
    }

    pub unsafe fn get_describer_impl_by_pointer_field_access(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<FieldAccess>,
            MatcherBase<FieldAccess>,
            0,
            MatcherBaseValuePolicyEqMatcher<FieldAccess, EqMatcher<FieldAccess>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<FieldAccess> { V_TABLE_FIELD_ACCESS.p() }
}

impl MatcherBase<IfValueParameters> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_IF_VALUE_PARAMETERS_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_if_value_parameters(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_IF_VALUE_PARAMETERS_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<*mut Node> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*mut Node>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_NODE_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_NODE_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_NODE_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*mut Node>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node(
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
        Self::match_and_explain_impl::<TNode<Context>, MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Context>>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn match_and_explain_impl_plain_heap_object_t_node(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<HeapObject>, MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<HeapObject>>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn match_and_explain_impl_plain_int_ptr_t(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<IntPtrT>, MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<IntPtrT>>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn match_and_explain_impl_plain_object(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<Object>, MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Object>>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn match_and_explain_impl_plain_uint32_t(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<Uint32T>, MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Uint32T>>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn match_and_explain_impl_plain_word32_t(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<TNode<Word32T>, MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Word32T>>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn match_and_explain_impl_plain_node(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<*mut Node, MatcherBaseValuePolicy<*mut Node, EqMatcher<*mut Node>>>(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node(
        m: *const Self,
        value: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherInterface::<*const *mut Node>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*mut Node, *const MatcherInterface<*const *mut Node>>::get::<*mut Node>(m),
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            MatcherDescriberInterface,
            MatcherBaseValuePolicyPtr<*mut Node, *const MatcherInterface<*mut Node>>,
            MatcherInterface<*mut Node>,
        >(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_2(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_matcher_interface(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_anything_matcher(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_anything_matcher(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_context(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<TNode<Context>>,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Context>>>,
            EqMatcher<TNode<Context>>,
        >(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_heap_object(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_value_policy::<
            ComparisonBase<TNode<HeapObject>>,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<HeapObject>>>,
            EqMatcher<TNode<HeapObject>>,
        >(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_int_ptr_t(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_value_policy::<
            ComparisonBase<TNode<IntPtrT>>,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<IntPtrT>>>,
            EqMatcher<TNode<IntPtrT>>,
        >(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_object(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<TNode<Object>>,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Object>>>,
            EqMatcher<TNode<Object>>,
        >(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_uint32_t(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_value_policy::<
            ComparisonBase<TNode<Uint32T>>,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Uint32T>>>,
            EqMatcher<TNode<Uint32T>>,
        >(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_word32_t(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_value_policy::<
            ComparisonBase<TNode<Word32T>>,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Word32T>>>,
            EqMatcher<TNode<Word32T>>,
        >(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_eq_matcher(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_value_policy::<
            ComparisonBase<*mut Node>,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<*mut Node>>,
            EqMatcher<*mut Node>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*mut Node>,
            MatcherInterface<*mut Node>,
            1,
            MatcherBaseValuePolicyPtr<*mut Node, *const MatcherInterface<*mut Node>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_2(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const *mut Node>,
            MatcherInterface<*const *mut Node>,
            1,
            MatcherBaseValuePolicyPtr<*mut Node, *const MatcherInterface<*const *mut Node>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_anything_matcher(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            AnythingMatcher,
            MatcherBase<*mut Node>,
            0,
            MatcherBaseValuePolicy<*mut Node, AnythingMatcher>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_context(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<TNode<Context>>,
            MatcherBase<*mut Node>,
            0,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Context>>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_heap_object(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<TNode<HeapObject>>,
            MatcherBase<*mut Node>,
            0,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<HeapObject>>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_int_ptr_t(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<TNode<IntPtrT>>,
            MatcherBase<*mut Node>,
            0,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<IntPtrT>>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_object(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<TNode<Object>>,
            MatcherBase<*mut Node>,
            0,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Object>>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_uint32_t(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<TNode<Uint32T>>,
            MatcherBase<*mut Node>,
            0,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Uint32T>>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_word32_t(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<TNode<Word32T>>,
            MatcherBase<*mut Node>,
            0,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Word32T>>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_eq_matcher(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<*mut Node>,
            MatcherBase<*mut Node>,
            0,
            MatcherBaseValuePolicy<*mut Node, EqMatcher<*mut Node>>,
        >(m)
    }
}

impl MatcherBase<*const *mut Node, *mut Node> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const *mut Node, *mut Node>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const *mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_NODE_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const *mut Node>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut Node, *mut Node>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const *mut Node>);
        Self::init::<
            *const MatcherInterface<*const *mut Node>,
            MatcherBaseValuePolicyPtr<*const *mut Node, *const MatcherInterface<*const *mut Node>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_NODE_2_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_NODE_2_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut Node, *mut Node>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_node(
        m: *const Self,
        value: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<*mut rt::c_void>::match_and_explain_mutrtcvoid(
            MatcherBaseValuePolicy::<*const *mut Node, EqMatcher<*mut rt::c_void>>::get::<*mut Node>(m)
                as *const ComparisonBase<*mut rt::c_void>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn match_and_explain_impl_plain_mutrtcvoid(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_node(p0, *p1, p2)
    }

    pub unsafe fn match_and_explain_impl_plain_node(
        p0: *const Self,
        p1: *const *mut Node,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<*mut Node, MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut Node>>>(
            p0, *p1, p2,
        )
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_node(
        m: *const Self,
        value: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherInterface::<*const *mut Node>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const *mut Node, *const MatcherInterface<*const *mut Node>>::get::<*mut Node>(
                m,
            ),
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_matcher_interface(m, os, negation)
    }

    #[inline]
    pub unsafe fn describe_impl_mutrtcvoid(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<*mut rt::c_void>::describe_negation_to_mutrtcvoid(
                MatcherBaseValuePolicy::<*const *mut Node, EqMatcher<*mut rt::c_void>>::get::<*mut Node>(m)
                    as *const ComparisonBase<*mut rt::c_void>,
                os,
            );
        } else {
            ComparisonBase::<*mut rt::c_void>::describe_to_mutrtcvoid(
                MatcherBaseValuePolicy::<*const *mut Node, EqMatcher<*mut rt::c_void>>::get::<*mut Node>(m)
                    as *const ComparisonBase<*mut rt::c_void>,
                os,
            );
        }
    }

    pub unsafe fn describe_impl_by_pointer_node_matcher_base_eq_matcher(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        Self::describe_impl_value_policy::<
            ComparisonBase<*mut Node>,
            MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut Node>>,
            EqMatcher<*mut Node>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const *mut Node>,
            MatcherInterface<*const *mut Node>,
            1,
            MatcherBaseValuePolicyPtr<*const *mut Node, *const MatcherInterface<*const *mut Node>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_mutrtcvoid(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<*mut rt::c_void>,
            MatcherBase<*const *mut Node, *mut Node>,
            0,
            MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut rt::c_void>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_node_matcher_base_eq_matcher(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<*mut Node>,
            MatcherBase<*const *mut Node, *mut Node>,
            0,
            MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut Node>>,
        >(m)
    }
}

impl MatcherBase<NumberOperationHint> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<NumberOperationHint>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<NumberOperationHint>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<NumberOperationHint>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<NumberOperationHint>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<NumberOperationHint>);
        // NOLINT
        Self::init::<
            EqMatcher<NumberOperationHint>,
            MatcherBaseValuePolicy<NumberOperationHint, EqMatcher<NumberOperationHint>>,
        >(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_number_operation_hint(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_number_operation_hint(
        p0: *const Self,
        p1: *const NumberOperationHint,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<
            NumberOperationHint,
            MatcherBaseValuePolicy<NumberOperationHint, EqMatcher<NumberOperationHint>>,
        >(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_number_operation_hint(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<NumberOperationHint>,
            MatcherBaseValuePolicy<NumberOperationHint, EqMatcher<NumberOperationHint>>,
            EqMatcher<NumberOperationHint>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_number_operation_hint(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<NumberOperationHint>,
            MatcherBase<NumberOperationHint>,
            0,
            MatcherBaseValuePolicy<NumberOperationHint, EqMatcher<NumberOperationHint>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<NumberOperationHint> {
        V_TABLE_NUMBER_OPERATION_HINT.p()
    }
}

impl MatcherBase<ObjectAccess> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_OBJECT_ACCESS_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_object_access(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_OBJECT_ACCESS_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<StackSlotRepresentation> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STACK_SLOT_REPRESENTATION_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_stack_slot_representation(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STACK_SLOT_REPRESENTATION_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }
}

impl MatcherBase<StoreRepresentation> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<StoreRepresentation>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<StoreRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STORE_REPRESENTATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<StoreRepresentation>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STORE_REPRESENTATION_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<StoreRepresentation>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<StoreRepresentation>);
        // NOLINT
        Self::init::<
            EqMatcher<StoreRepresentation>,
            MatcherBaseValuePolicy<StoreRepresentation, EqMatcher<StoreRepresentation>>,
        >(this, m);
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: (*other).vtable,
            buffer: (*other).buffer,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STORE_REPRESENTATION_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_store_representation(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STORE_REPRESENTATION_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_store_representation(
        m: *const Self,
        value: StoreRepresentation,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<StoreRepresentation>::match_and_explain(
            MatcherBaseValuePolicy::<StoreRepresentation, EqMatcher<StoreRepresentation>>::get::<StoreRepresentation>(m)
                as *const ComparisonBase<StoreRepresentation>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn match_and_explain_impl_plain_store_representation(
        p0: *const Self,
        p1: *const StoreRepresentation,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_store_representation(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_store_representation(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<StoreRepresentation>,
            MatcherBaseValuePolicy<StoreRepresentation, EqMatcher<StoreRepresentation>>,
            EqMatcher<StoreRepresentation>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_store_representation(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<StoreRepresentation>,
            MatcherBase<StoreRepresentation>,
            0,
            MatcherBaseValuePolicy<StoreRepresentation, EqMatcher<StoreRepresentation>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<StoreRepresentation> {
        V_TABLE_STORE_REPRESENTATION.p()
    }
}

impl MatcherBase<Status> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<Status>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STATUS_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<Status>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<Status>);
        Self::init::<*const MatcherInterface<Status>, MatcherBaseValuePolicyPtr<Status, *const MatcherInterface<Status>>>(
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
        this.base.vptr = rt::table!(MATCHER_BASE_STATUS_2_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_STATUS_2_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<Status>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_status(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STATUS_2_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_matcher_interface(
        p0: *const Self,
        p1: *const Status,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl_matcher_interface(p0, *p1, p2)
    }

    pub unsafe fn describe_impl_by_pointer_status(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            MatcherDescriberInterface,
            MatcherBaseValuePolicyPtr<Status, *const MatcherInterface<Status>>,
            MatcherInterface<Status>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_status(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<Status>,
            MatcherInterface<Status>,
            1,
            MatcherBaseValuePolicyPtr<Status, *const MatcherInterface<Status>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Status> { V_TABLE_STATUS.p() }
}

impl MatcherBase<*const string, string> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut impl_: *const MatcherInterface<*const string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const string, string>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const string>);
        Self::init::<
            *const MatcherInterface<*const string>,
            MatcherBaseValuePolicyPtr<*const string, *const MatcherInterface<*const string>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn construct_from_m_str(this: *mut Self, m: *const EqMatcher<*const i8>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const string, string>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const string>);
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
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
        if Self::is_shared(&raw const this) {
            SharedPayloadBase::ref_(*this.buffer.shared());
        }
        this
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_string_str(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<*const i8>::match_and_explain(
            MatcherBaseValuePolicy::<*const string, EqMatcher<*const i8>>::get::<string>(m)
                as *const ComparisonBase<*const i8>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_string_matcher_interface(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherInterface::<*const string>::match_and_explain(
            MatcherBaseValuePolicyPtr::<*const string, *const MatcherInterface<*const string>>::get::<string>(m),
            value,
            listener,
        )
    }

    pub unsafe fn describe_impl_by_pointer_string(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_matcher_interface(m, os, negation)
    }

    pub unsafe fn describe_impl_by_pointer_string_str(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_value_policy::<
            ComparisonBase<*const i8>,
            MatcherBaseValuePolicy<*const string, EqMatcher<*const i8>>,
            EqMatcher<*const i8>,
        >(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            MatcherInterface<*const string>,
            MatcherInterface<*const string>,
            1,
            MatcherBaseValuePolicyPtr<*const string, *const MatcherInterface<*const string>>,
        >(m)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_str(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<*const i8>,
            MatcherBase<*const string, string>,
            0,
            MatcherBaseValuePolicy<*const string, EqMatcher<*const i8>>,
        >(m)
    }
}

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE: rt::Const<
    MatcherBaseVTable<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>,
> = rt::Const::new(MatcherBaseVTable::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> {
    match_and_explain: Some(
        MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::match_and_explain_impl_isolate_tuple,
    ),
    describe: Some(
        MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::describe_impl_by_pointer_isolate,
    ),
    get_describer: Some(
        MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::get_describer_impl_by_pointer_isolate,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_EMBEDDER_STACK_STATE: rt::Const<MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState>> = rt::Const::new(MatcherBaseVTable::<*const EmbedderStackState, EmbedderStackState> { match_and_explain: Some(MatcherBase::<*const EmbedderStackState, EmbedderStackState>::match_and_explain_impl_plain_embedder_stack_state), describe: Some(MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_impl_by_pointer_embedder_stack_state), get_describer: Some(MatcherBase::<*const EmbedderStackState, EmbedderStackState>::get_describer_impl_by_pointer_embedder_stack_state), shared_destroy: None, _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_TASK: rt::Const<MatcherBaseVTable<unique_ptr<Task, default_delete<Task>>>> = rt::Const::new(MatcherBaseVTable::<unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>> { match_and_explain: Some(<MatcherBase<unique_ptr<Task, default_delete<Task>>>>::match_and_explain_impl_task), describe: Some(<MatcherBase<unique_ptr<Task, default_delete<Task>>>>::describe_impl_by_pointer_task_matcher_base_anything_matcher), get_describer: Some(<MatcherBase<unique_ptr<Task, default_delete<Task>>>>::get_describer_impl_by_pointer_task_matcher_base_anything_matcher), shared_destroy: None, _of: std::marker::PhantomData });

pub static V_TABLE_BASIC_BLOCK_PTR: rt::Const<MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock>> =
    rt::Const::new(MatcherBaseVTable::<*const *mut BasicBlock, *mut BasicBlock> {
        match_and_explain: Some(
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::match_and_explain_impl_plain_basic_block,
        ),
        describe: Some(
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_impl_by_pointer_basic_block_ptr,
        ),
        get_describer: Some(
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::get_describer_impl_by_pointer_basic_block_ptr,
        ),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U32_ARRAY: rt::Const<MatcherBaseVTable<*const [u32; 4], [u32; 4]>> =
    rt::Const::new(MatcherBaseVTable::<*const [u32; 4], [u32; 4]> {
        match_and_explain: Some(
            MatcherBase::<*const [u32; 4], [u32; 4]>::match_and_explain_impl_matcher_interface_u32_array,
        ),
        describe: Some(MatcherBase::<*const [u32; 4], [u32; 4]>::describe_impl_by_pointer_u32_array),
        get_describer: Some(MatcherBase::<*const [u32; 4], [u32; 4]>::get_describer_impl_by_pointer_u32_array),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const [u32; 4]>>>::destroy_with_shared_u32_array,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U32_EQ_MATCHER_U32_2: rt::Const<MatcherBaseVTable<*const u32, u32>> =
    rt::Const::new(MatcherBaseVTable::<*const u32, u32> {
        match_and_explain: Some(MatcherBase::<*const u32, u32>::match_and_explain_impl_plain_u32),
        describe: Some(MatcherBase::<*const u32, u32>::describe_impl_by_pointer_u32),
        get_describer: Some(MatcherBase::<*const u32, u32>::get_describer_impl_by_pointer_u32),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_TUPLE_3: rt::Const<MatcherBaseVTableNode_2> =
    rt::Const::new(MatcherBaseVTableNode_2 {
        match_and_explain: Some(MatcherBaseNode_2::match_and_explain_impl_node_tuple),
        describe: Some(MatcherBaseNode_2::describe_impl_by_pointer_node),
        get_describer: Some(MatcherBaseNode_2::get_describer_impl_by_pointer_node),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U8_EQ_MATCHER: rt::Const<MatcherBaseVTable<*const u8, u8>> =
    rt::Const::new(MatcherBaseVTable::<*const u8, u8> {
        match_and_explain: Some(MatcherBase::<*const u8, u8>::match_and_explain_impl_plain_u8),
        describe: Some(MatcherBase::<*const u8, u8>::describe_impl_u8),
        get_describer: Some(MatcherBase::<*const u8, u8>::get_describer_impl_by_pointer_u8_matcher_base),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ISIZE: rt::Const<MatcherBaseVTable<isize>> = rt::Const::new(MatcherBaseVTable::<isize, isize> {
    match_and_explain: Some(<MatcherBase<isize>>::match_and_explain_impl_plain_isize),
    describe: Some(<MatcherBase<isize>>::describe_impl_by_pointer_isize),
    get_describer: Some(<MatcherBase<isize>>::get_describer_impl_by_pointer_isize),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_2: rt::Const<
    MatcherBaseVTable<*const TupleIsolateU32, TupleIsolateU32>,
> = rt::Const::new(MatcherBaseVTable::<*const TupleIsolateU32, TupleIsolateU32> {
    match_and_explain: Some(
        MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::match_and_explain_impl_isolate_tuple,
    ),
    describe: Some(MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::describe_impl_by_pointer_isolate),
    get_describer: Some(MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::get_describer_impl_by_pointer_isolate),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_NODE_VECTOR: rt::Const<MatcherBaseVTable<*const NodeVector, NodeVector>> = rt::Const::new(MatcherBaseVTable::<*const NodeVector, NodeVector> { match_and_explain: Some(MatcherBase::<*const NodeVector, NodeVector>::match_and_explain_impl_matcher_interface_node_vector), describe: Some(MatcherBase::<*const NodeVector, NodeVector>::describe_impl_by_pointer_node_vector), get_describer: Some(MatcherBase::<*const NodeVector, NodeVector>::get_describer_impl_by_pointer_node_vector), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const NodeVector>>>::destroy_with_shared_node_vector), _of: std::marker::PhantomData });

pub static V_TABLE_HEAP_OBJECT_HANDLE: rt::Const<MatcherBaseVTable<Handle<HeapObject>>> =
    rt::Const::new(MatcherBaseVTable::<Handle<HeapObject>, Handle<HeapObject>> {
        match_and_explain: Some(<MatcherBase<Handle<HeapObject>>>::match_and_explain_impl_plain_heap_object_handle),
        describe: Some(<MatcherBase<Handle<HeapObject>>>::describe_impl_heap_object),
        get_describer: Some(<MatcherBase<Handle<HeapObject>>>::get_describer_impl_by_pointer_heap_object),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_BASIC_BLOCK_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<*const BasicBlock, BasicBlock>> = rt::Const::new(MatcherBaseVTable::<*const BasicBlock, BasicBlock> { match_and_explain: Some(MatcherBase::<*const BasicBlock, BasicBlock>::match_and_explain_impl_matcher_interface_basic_block), describe: Some(MatcherBase::<*const BasicBlock, BasicBlock>::describe_impl_by_pointer_basic_block), get_describer: Some(MatcherBase::<*const BasicBlock, BasicBlock>::get_describer_impl_by_pointer_basic_block), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const BasicBlock>>>::destroy_with_shared_basic_block), _of: std::marker::PhantomData });

pub static V_TABLE_MACHINE_TYPE: rt::Const<MatcherBaseVTable<MachineType>> =
    rt::Const::new(MatcherBaseVTable::<MachineType, MachineType> {
        match_and_explain: Some(<MatcherBase<MachineType>>::match_and_explain_impl_plain_machine_type),
        describe: Some(<MatcherBase<MachineType>>::describe_impl_by_pointer_machine_type),
        get_describer: Some(<MatcherBase<MachineType>>::get_describer_impl_by_pointer_machine_type),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_VALUE: rt::Const<MatcherBaseVTable<*const Local<Value>, Local<Value>>> =
    rt::Const::new(MatcherBaseVTable::<*const Local<Value>, Local<Value>> {
        match_and_explain: Some(
            MatcherBase::<*const Local<Value>, Local<Value>>::match_and_explain_impl_matcher_interface_value,
        ),
        describe: Some(MatcherBase::<*const Local<Value>, Local<Value>>::describe_impl_by_pointer_value),
        get_describer: Some(MatcherBase::<*const Local<Value>, Local<Value>>::get_describer_impl_by_pointer_value),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const Local<Value>>>>::destroy_with_shared_value,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_BASIC_BLOCK_VECTOR: rt::Const<MatcherBaseVTable<*const BasicBlockVector, BasicBlockVector>> = rt::Const::new(MatcherBaseVTable::<*const BasicBlockVector, BasicBlockVector> { match_and_explain: Some(MatcherBase::<*const BasicBlockVector, BasicBlockVector>::match_and_explain_impl_matcher_interface_basic_block_vector), describe: Some(MatcherBase::<*const BasicBlockVector, BasicBlockVector>::describe_impl_by_pointer_basic_block_vector), get_describer: Some(MatcherBase::<*const BasicBlockVector, BasicBlockVector>::get_describer_impl_by_pointer_basic_block_vector), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const BasicBlockVector>>>::destroy_with_shared_basic_block_vector), _of: std::marker::PhantomData });

pub static V_TABLE_STATUS: rt::Const<MatcherBaseVTable<Status>> = rt::Const::new(MatcherBaseVTable::<Status, Status> {
    match_and_explain: Some(<MatcherBase<Status>>::match_and_explain_impl_plain_matcher_interface),
    describe: Some(<MatcherBase<Status>>::describe_impl_by_pointer_status),
    get_describer: Some(<MatcherBase<Status>>::get_describer_impl_by_pointer_status),
    shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<Status>>>::destroy_with_shared_status),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_U16_VECTOR: rt::Const<MatcherBaseVTableU16> = rt::Const::new(MatcherBaseVTableU16 {
    match_and_explain: Some(MatcherBaseU16::match_and_explain_impl_matcher_interface_u16),
    describe: Some(MatcherBaseU16::describe_impl_by_pointer_u16),
    get_describer: Some(MatcherBaseU16::get_describer_impl_by_pointer_u16),
    shared_destroy: Some(SharedPayload::<UniquePtrU16MatcherInterface>::destroy_with_shared_u16),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_ANYTHING_MATCHER_GC_CONFIG: rt::Const<MatcherBaseVTable<GCConfig>> =
    rt::Const::new(MatcherBaseVTable::<GCConfig, GCConfig> {
        match_and_explain: Some(<MatcherBase<GCConfig>>::match_and_explain_impl_gc_config),
        describe: Some(<MatcherBase<GCConfig>>::describe_impl_by_pointer_gc_config_matcher_base_anything_matcher),
        get_describer: Some(
            <MatcherBase<GCConfig>>::get_describer_impl_by_pointer_gc_config_matcher_base_anything_matcher,
        ),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_GC_CONFIG: rt::Const<MatcherBaseVTable<GCConfig>> =
    rt::Const::new(MatcherBaseVTable::<GCConfig, GCConfig> {
        match_and_explain: Some(<MatcherBase<GCConfig>>::match_and_explain_impl_matcher_interface_gc_config),
        describe: Some(<MatcherBase<GCConfig>>::describe_impl_by_pointer_gc_config_matcher_base),
        get_describer: Some(<MatcherBase<GCConfig>>::get_describer_impl_by_pointer_gc_config_matcher_base),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const GCConfig>>>::destroy_with_shared_gc_config,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_SHARED_ARRAY_BUFFER: rt::Const<MatcherBaseVTable<Local<SharedArrayBuffer>>> =
    rt::Const::new(MatcherBaseVTable::<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>> {
        match_and_explain: Some(<MatcherBase<Local<SharedArrayBuffer>>>::match_and_explain_impl_shared_array_buffer),
        describe: Some(<MatcherBase<Local<SharedArrayBuffer>>>::describe_impl_by_pointer_shared_array_buffer),
        get_describer: Some(<MatcherBase<Local<SharedArrayBuffer>>>::get_describer_impl_by_pointer_shared_array_buffer),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_TUPLE: rt::Const<
    MatcherBaseVTable<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>,
> = rt::Const::new(MatcherBaseVTable::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>> {
    match_and_explain: Some(
        MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::match_and_explain_impl_node_tuple,
    ),
    describe: Some(MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::describe_impl_by_pointer_node),
    get_describer: Some(
        MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::get_describer_impl_by_pointer_node,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_FIELD_ACCESS: rt::Const<MatcherBaseVTable<FieldAccess>> =
    rt::Const::new(MatcherBaseVTable::<FieldAccess, FieldAccess> {
        match_and_explain: Some(<MatcherBase<FieldAccess>>::match_and_explain_impl_field_access),
        describe: Some(<MatcherBase<FieldAccess>>::describe_impl_field_access),
        get_describer: Some(<MatcherBase<FieldAccess>>::get_describer_impl_by_pointer_field_access),
        shared_destroy: Some(SharedPayload::<EqMatcher<FieldAccess>>::destroy_with_shared_field_access),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE_TUPLE_2: rt::Const<MatcherBaseVTableNode_3> =
    rt::Const::new(MatcherBaseVTableNode_3 {
        match_and_explain: Some(MatcherBaseNode_3::match_and_explain_impl_node_tuple),
        describe: Some(MatcherBaseNode_3::describe_impl_by_pointer_node),
        get_describer: Some(MatcherBaseNode_3::get_describer_impl_by_pointer_node),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_F64_EQ_MATCHER: rt::Const<MatcherBaseVTable<f64>> = rt::Const::new(MatcherBaseVTable::<f64, f64> {
    match_and_explain: Some(<MatcherBase<f64>>::match_and_explain_impl_plain_f64),
    describe: Some(<MatcherBase<f64>>::describe_impl_by_pointer_f64_eq_matcher),
    get_describer: Some(<MatcherBase<f64>>::get_describer_impl_by_pointer_f64_eq_matcher),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_F64_MATCHER_INTERFACE_2: rt::Const<MatcherBaseVTable<f64>> =
    rt::Const::new(MatcherBaseVTable::<f64, f64> {
        match_and_explain: Some(<MatcherBase<f64>>::match_and_explain_impl_matcher_interface_f64),
        describe: Some(<MatcherBase<f64>>::describe_impl_by_pointer_f64),
        get_describer: Some(<MatcherBase<f64>>::get_describer_impl_by_pointer_f64),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const f64>>>::destroy_with_shared_f64,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_F64_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<f64>> =
    rt::Const::new(MatcherBaseVTable::<f64, f64> {
        match_and_explain: Some(<MatcherBase<f64>>::match_and_explain_impl_plain_matcher_interface),
        describe: Some(<MatcherBase<f64>>::describe_impl_by_pointer_f64_2),
        get_describer: Some(<MatcherBase<f64>>::get_describer_impl_by_pointer_f64_2),
        shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<f64>>>::destroy_with_shared_f64),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_TRY_ABORT_RESULT_EQ_MATCHER: rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>> = rt::Const::new(MatcherBaseVTable::<*const TryAbortResult, TryAbortResult> { match_and_explain: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::match_and_explain_impl_plain_try_abort_result), describe: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_impl_by_pointer_try_abort_result_eq_matcher), get_describer: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::get_describer_impl_by_pointer_try_abort_result_eq_matcher), shared_destroy: None, _of: std::marker::PhantomData });

pub static V_TABLE_TRY_ABORT_RESULT_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>> = rt::Const::new(MatcherBaseVTable::<*const TryAbortResult, TryAbortResult> { match_and_explain: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::match_and_explain_impl_matcher_interface_try_abort_result), describe: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_impl_by_pointer_try_abort_result), get_describer: Some(MatcherBase::<*const TryAbortResult, TryAbortResult>::get_describer_impl_by_pointer_try_abort_result), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const TryAbortResult>>>::destroy_with_shared_try_abort_result), _of: std::marker::PhantomData });

pub static V_TABLE_STORE_REPRESENTATION: rt::Const<MatcherBaseVTable<StoreRepresentation>> =
    rt::Const::new(MatcherBaseVTable::<StoreRepresentation, StoreRepresentation> {
        match_and_explain: Some(<MatcherBase<StoreRepresentation>>::match_and_explain_impl_plain_store_representation),
        describe: Some(<MatcherBase<StoreRepresentation>>::describe_impl_by_pointer_store_representation),
        get_describer: Some(<MatcherBase<StoreRepresentation>>::get_describer_impl_by_pointer_store_representation),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_VECTOR_2: rt::Const<MatcherBaseVTable<*const ConstVector<i32>, ConstVector<i32>>> = rt::Const::new(MatcherBaseVTable::<*const ConstVector<i32>, ConstVector<i32>> { match_and_explain: Some(MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::match_and_explain_impl_matcher_interface_i32_vector), describe: Some(MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::describe_impl_by_pointer_i32_vector_vector), get_describer: Some(MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::get_describer_impl_by_pointer_i32_vector_vector), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const ConstVector<i32>>>>::destroy_with_shared_i32_vector), _of: std::marker::PhantomData });

pub static V_TABLE_OBJECT_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<*const TNode<Object>, TNode<Object>>> =
    rt::Const::new(MatcherBaseVTable::<*const TNode<Object>, TNode<Object>> {
        match_and_explain: Some(
            MatcherBase::<*const TNode<Object>, TNode<Object>>::match_and_explain_impl_matcher_interface_object,
        ),
        describe: Some(MatcherBase::<*const TNode<Object>, TNode<Object>>::describe_impl_by_pointer_object),
        get_describer: Some(MatcherBase::<*const TNode<Object>, TNode<Object>>::get_describer_impl_by_pointer_object),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Object>>>>::destroy_with_shared_object,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STATUS_2: rt::Const<MatcherBaseVTable<*const Status, Status>> =
    rt::Const::new(MatcherBaseVTable::<*const Status, Status> {
        match_and_explain: Some(MatcherBase::<*const Status, Status>::match_and_explain_impl_matcher_interface_status),
        describe: Some(MatcherBase::<*const Status, Status>::describe_impl_by_pointer_status),
        get_describer: Some(MatcherBase::<*const Status, Status>::get_describer_impl_by_pointer_status),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const Status>>>::destroy_with_shared_status,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_CONTEXT_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<*const TNode<Context>, TNode<Context>>> = rt::Const::new(MatcherBaseVTable::<*const TNode<Context>, TNode<Context>> { match_and_explain: Some(MatcherBase::<*const TNode<Context>, TNode<Context>>::match_and_explain_impl_matcher_interface_context), describe: Some(MatcherBase::<*const TNode<Context>, TNode<Context>>::describe_impl_by_pointer_context), get_describer: Some(MatcherBase::<*const TNode<Context>, TNode<Context>>::get_describer_impl_by_pointer_context), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Context>>>>::destroy_with_shared_context), _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE: rt::Const<MatcherBaseVTable<*mut Isolate>> =
    rt::Const::new(MatcherBaseVTable::<*mut Isolate, *mut Isolate> {
        match_and_explain: Some(<MatcherBase<*mut Isolate>>::match_and_explain_impl_isolate),
        describe: Some(<MatcherBase<*mut Isolate>>::describe_impl_by_pointer_isolate_matcher_base),
        get_describer: Some(<MatcherBase<*mut Isolate>>::get_describer_impl_by_pointer_isolate_matcher_base),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ISOLATE: rt::Const<MatcherBaseVTable<*mut Isolate>> =
    rt::Const::new(MatcherBaseVTable::<*mut Isolate, *mut Isolate> {
        match_and_explain: Some(<MatcherBase<*mut Isolate>>::match_and_explain_impl_plain_isolate),
        describe: Some(<MatcherBase<*mut Isolate>>::describe_impl_by_pointer_isolate_matcher_base_isolate),
        get_describer: Some(<MatcherBase<*mut Isolate>>::get_describer_impl_by_pointer_isolate_matcher_base_isolate),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_INT32_T: rt::Const<MatcherBaseVTable<*const TNode<Int32T>, TNode<Int32T>>> = rt::Const::new(MatcherBaseVTable::<*const TNode<Int32T>, TNode<Int32T>> { match_and_explain: Some(MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::match_and_explain_impl_matcher_interface_int32_t), describe: Some(MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::describe_impl_by_pointer_int32_t), get_describer: Some(MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::get_describer_impl_by_pointer_int32_t), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Int32T>>>>::destroy_with_shared_int32_t), _of: std::marker::PhantomData });

pub static V_TABLE_I8: rt::Const<MatcherBaseVTable<*const *mut i8, *mut i8>> =
    rt::Const::new(MatcherBaseVTable::<*const *mut i8, *mut i8> {
        match_and_explain: Some(MatcherBase::<*const *mut i8, *mut i8>::match_and_explain_impl_matcher_interface_i8),
        describe: Some(MatcherBase::<*const *mut i8, *mut i8>::describe_impl_by_pointer),
        get_describer: Some(MatcherBase::<*const *mut i8, *mut i8>::get_describer_impl_by_pointer),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const *mut i8>>>::destroy_with_shared_i8,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_USIZE: rt::Const<MatcherBaseVTable<*const tuple_1_4, tuple_1_4>> =
    rt::Const::new(MatcherBaseVTable::<*const tuple_1_4, tuple_1_4> {
        match_and_explain: Some(MatcherBase::<*const tuple_1_4, tuple_1_4>::match_and_explain_impl_usize),
        describe: Some(MatcherBase::<*const tuple_1_4, tuple_1_4>::describe_impl_by_pointer_usize),
        get_describer: Some(MatcherBase::<*const tuple_1_4, tuple_1_4>::get_describer_impl_by_pointer_usize),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STRING_VECTOR: rt::Const<MatcherBaseVTableString> = rt::Const::new(MatcherBaseVTableString {
    match_and_explain: Some(MatcherBaseString::match_and_explain_impl_matcher_interface_string_vector),
    describe: Some(MatcherBaseString::describe_impl_by_pointer_string_vector),
    get_describer: Some(MatcherBaseString::get_describer_impl_by_pointer_string_vector),
    shared_destroy: Some(SharedPayload::<UniquePtrStringVector>::destroy_with_shared_string_vector),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_I32_SPAN: rt::Const<MatcherBaseVTable<*const span<i32>, span<i32>>> =
    rt::Const::new(MatcherBaseVTable::<*const span<i32>, span<i32>> {
        match_and_explain: Some(
            MatcherBase::<*const span<i32>, span<i32>>::match_and_explain_impl_matcher_interface_i32_span_2,
        ),
        describe: Some(MatcherBase::<*const span<i32>, span<i32>>::describe_impl_by_pointer_i32_span_2),
        get_describer: Some(MatcherBase::<*const span<i32>, span<i32>>::get_describer_impl_by_pointer_i32_span_2),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const span<i32>>>>::destroy_with_shared_i32_span_2,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_VECTOR_3: rt::Const<MatcherBaseVTableI32Vector> = rt::Const::new(MatcherBaseVTableI32Vector {
    match_and_explain: Some(MatcherBaseI32Vector::match_and_explain_impl_matcher_interface_i32_vector),
    describe: Some(MatcherBaseI32Vector::describe_impl_by_pointer_i32_vector),
    get_describer: Some(MatcherBaseI32Vector::get_describer_impl_by_pointer_i32_vector),
    shared_destroy: Some(SharedPayload::<UniquePtrI32VectorMatcherInterface>::destroy_with_shared_i32_vector),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_USE_COUNTER_FEATURE_PAIR: rt::Const<MatcherBaseVTableUseCounterFeature> =
    rt::Const::new(MatcherBaseVTableUseCounterFeature {
        match_and_explain: Some(MatcherBaseUseCounterFeature::match_and_explain_impl_plain_use_counter_feature),
        describe: Some(MatcherBaseUseCounterFeature::describe_impl_use_counter_feature),
        get_describer: Some(MatcherBaseUseCounterFeature::get_describer_impl_by_pointer_use_counter_feature_pair),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_VECTOR: rt::Const<MatcherBaseVTable<*const Vector<i32>, Vector<i32>>> = rt::Const::new(MatcherBaseVTable::<*const Vector<i32>, Vector<i32>> { match_and_explain: Some(MatcherBase::<*const Vector<i32>, Vector<i32>>::match_and_explain_impl_matcher_interface_i32_vector), describe: Some(MatcherBase::<*const Vector<i32>, Vector<i32>>::describe_impl_by_pointer_i32_vector_vector), get_describer: Some(MatcherBase::<*const Vector<i32>, Vector<i32>>::get_describer_impl_by_pointer_i32_vector_vector), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const Vector<i32>>>>::destroy_with_shared_i32_vector), _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_SOURCE_LOCATION: rt::Const<
    MatcherBaseVTable<*const SourceLocation, SourceLocation>,
> = rt::Const::new(MatcherBaseVTable::<*const SourceLocation, SourceLocation> {
    match_and_explain: Some(
        MatcherBase::<*const SourceLocation, SourceLocation>::match_and_explain_impl_source_location,
    ),
    describe: Some(MatcherBase::<*const SourceLocation, SourceLocation>::describe_impl_by_pointer_source_location),
    get_describer: Some(
        MatcherBase::<*const SourceLocation, SourceLocation>::get_describer_impl_by_pointer_source_location,
    ),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_STRING_UNORDERED_SET: rt::Const<MatcherBaseVTable<*const UnorderedSetString, UnorderedSetString>> = rt::Const::new(MatcherBaseVTable::<*const UnorderedSetString, UnorderedSetString> { match_and_explain: Some(MatcherBase::<*const UnorderedSetString, UnorderedSetString>::match_and_explain_impl_matcher_interface_string_unordered_set), describe: Some(MatcherBase::<*const UnorderedSetString, UnorderedSetString>::describe_impl_by_pointer_string_unordered_set), get_describer: Some(MatcherBase::<*const UnorderedSetString, UnorderedSetString>::get_describer_impl_by_pointer_string_unordered_set), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const UnorderedSetString>>>::destroy_with_shared_string_unordered_set), _of: std::marker::PhantomData });

pub static V_TABLE_USIZE_BIT_MASK: rt::Const<MatcherBaseVTableUsize> = rt::Const::new(MatcherBaseVTableUsize {
    match_and_explain: Some(MatcherBaseUsize::match_and_explain_impl_matcher_interface_usize),
    describe: Some(MatcherBaseUsize::describe_impl_by_pointer_usize_bit_mask),
    get_describer: Some(MatcherBaseUsize::get_describer_impl_by_pointer_usize_bit_mask),
    shared_destroy: Some(SharedPayload::<UniquePtrUsizeBitMask>::destroy_with_shared_usize),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_NODE_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_matcher_interface),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*mut Node>>>::destroy_with_shared_node,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_CONTEXT_EQ_MATCHER: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_context),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base_context),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base_context),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_UINT32_T_EQ_MATCHER: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_uint32_t),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base_uint32_t),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base_uint32_t),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_NODE: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_node),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base_anything_matcher),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base_anything_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_WORD32_T: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_word32_t),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base_word32_t),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base_word32_t),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_INT_PTR_T_EQ_MATCHER: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_int_ptr_t),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base_int_ptr_t),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base_int_ptr_t),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_EQ_MATCHER: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_node),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base_eq_matcher),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base_eq_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_MATCHER_INTERFACE_2: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_matcher_interface_node),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base_2),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base_2),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const *mut Node>>>::destroy_with_shared_node,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_OBJECT_EQ_MATCHER: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_object),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base_object),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base_object),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_HEAP_OBJECT_T_NODE: rt::Const<MatcherBaseVTable<*mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*mut Node, *mut Node> {
        match_and_explain: Some(<MatcherBase<*mut Node>>::match_and_explain_impl_plain_heap_object_t_node),
        describe: Some(<MatcherBase<*mut Node>>::describe_impl_by_pointer_node_matcher_base_heap_object),
        get_describer: Some(<MatcherBase<*mut Node>>::get_describer_impl_by_pointer_node_matcher_base_heap_object),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_UINT_PTR_T: rt::Const<MatcherBaseVTable<*const TNode<UintPtrT>, TNode<UintPtrT>>> = rt::Const::new(MatcherBaseVTable::<*const TNode<UintPtrT>, TNode<UintPtrT>> { match_and_explain: Some(MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::match_and_explain_impl_matcher_interface_uint_ptr_t), describe: Some(MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::describe_impl_by_pointer_uint_ptr_t), get_describer: Some(MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::get_describer_impl_by_pointer_uint_ptr_t), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const TNode<UintPtrT>>>>::destroy_with_shared_uint_ptr_t), _of: std::marker::PhantomData });

pub static V_TABLE_USIZE_EQ_MATCHER: rt::Const<MatcherBaseVTable<usize>> =
    rt::Const::new(MatcherBaseVTable::<usize, usize> {
        match_and_explain: Some(<MatcherBase<usize>>::match_and_explain_impl_plain_usize),
        describe: Some(<MatcherBase<usize>>::describe_impl_by_pointer_usize_matcher_base_usize),
        get_describer: Some(<MatcherBase<usize>>::get_describer_impl_by_pointer_usize_matcher_base_usize),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U32_EQ_MATCHER_U32: rt::Const<MatcherBaseVTable<u32>> =
    rt::Const::new(MatcherBaseVTable::<u32, u32> {
        match_and_explain: Some(<MatcherBase<u32>>::match_and_explain_impl_plain_u32),
        describe: Some(<MatcherBase<u32>>::describe_impl_by_pointer_u32),
        get_describer: Some(<MatcherBase<u32>>::get_describer_impl_by_pointer_u32),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_OBJECT: rt::Const<MatcherBaseVTable<Local<v8_object::Object>>> =
    rt::Const::new(MatcherBaseVTable::<Local<v8_object::Object>, Local<v8_object::Object>> {
        match_and_explain: Some(<MatcherBase<Local<v8_object::Object>>>::match_and_explain_impl_object),
        describe: Some(<MatcherBase<Local<v8_object::Object>>>::describe_impl_by_pointer_object_local),
        get_describer: Some(<MatcherBase<Local<v8_object::Object>>>::get_describer_impl_by_pointer_object_local),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_EQ_MATCHER_2: rt::Const<MatcherBaseVTable<*const i32, i32>> =
    rt::Const::new(MatcherBaseVTable::<*const i32, i32> {
        match_and_explain: Some(MatcherBase::<*const i32, i32>::match_and_explain_impl_plain_i32),
        describe: Some(MatcherBase::<*const i32, i32>::describe_impl_by_pointer_i32_eq_matcher),
        get_describer: Some(MatcherBase::<*const i32, i32>::get_describer_impl_by_pointer_i32_eq_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<*const i32, i32>> = rt::Const::new(MatcherBaseVTable::<*const i32, i32> { match_and_explain: Some(MatcherBase::<*const i32, i32>::match_and_explain_impl_matcher_interface_i32_matcher_interface), describe: Some(MatcherBase::<*const i32, i32>::describe_impl_by_pointer_i32), get_describer: Some(MatcherBase::<*const i32, i32>::get_describer_impl_by_pointer_i32), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const i32>>>::destroy_with_shared_i32_matcher_interface), _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_3: rt::Const<MatcherBaseVTableIsolate> =
    rt::Const::new(MatcherBaseVTableIsolate {
        match_and_explain: Some(MatcherBaseIsolate::match_and_explain_impl_isolate_tuple),
        describe: Some(MatcherBaseIsolate::describe_impl_by_pointer_isolate),
        get_describer: Some(MatcherBaseIsolate::get_describer_impl_by_pointer_isolate),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_MACHINE_REPRESENTATION: rt::Const<MatcherBaseVTable<MachineRepresentation>> =
    rt::Const::new(MatcherBaseVTable::<MachineRepresentation, MachineRepresentation> {
        match_and_explain: Some(
            <MatcherBase<MachineRepresentation>>::match_and_explain_impl_plain_machine_representation,
        ),
        describe: Some(<MatcherBase<MachineRepresentation>>::describe_impl_by_pointer_machine_representation),
        get_describer: Some(<MatcherBase<MachineRepresentation>>::get_describer_impl_by_pointer_machine_representation),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_TASK_TUPLE: rt::Const<MatcherBaseVTableTaskTuple> =
    rt::Const::new(MatcherBaseVTableTaskTuple {
        match_and_explain: Some(MatcherBaseTaskTuple::match_and_explain_impl_task_tuple),
        describe: Some(MatcherBaseTaskTuple::describe_impl_by_pointer_task),
        get_describer: Some(MatcherBaseTaskTuple::get_describer_impl_by_pointer_task),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_USES: rt::Const<MatcherBaseVTable<*const NodeUses, NodeUses>> =
    rt::Const::new(MatcherBaseVTable::<*const NodeUses, NodeUses> {
        match_and_explain: Some(
            MatcherBase::<*const NodeUses, NodeUses>::match_and_explain_impl_matcher_interface_node_uses,
        ),
        describe: Some(MatcherBase::<*const NodeUses, NodeUses>::describe_impl_by_pointer_node_uses),
        get_describer: Some(MatcherBase::<*const NodeUses, NodeUses>::get_describer_impl_by_pointer_node_uses),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const NodeUses>>>::destroy_with_shared_node_uses,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U32_EQ_MATCHER_USIZE: rt::Const<MatcherBaseVTable<*const usize, usize>> =
    rt::Const::new(MatcherBaseVTable::<*const usize, usize> {
        match_and_explain: Some(MatcherBase::<*const usize, usize>::match_and_explain_impl_plain_u32),
        describe: Some(MatcherBase::<*const usize, usize>::describe_impl_by_pointer_usize_matcher_base),
        get_describer: Some(MatcherBase::<*const usize, usize>::get_describer_impl_by_pointer_usize_matcher_base),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STRING_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<*const string, string>> = rt::Const::new(MatcherBaseVTable::<*const string, string> { match_and_explain: Some(MatcherBase::<*const string, string>::match_and_explain_impl_matcher_interface_string_matcher_interface), describe: Some(MatcherBase::<*const string, string>::describe_impl_by_pointer_string), get_describer: Some(MatcherBase::<*const string, string>::get_describer_impl_by_pointer_string), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const string>>>::destroy_with_shared_string_matcher_interface), _of: std::marker::PhantomData });

pub static V_TABLE_STR: rt::Const<MatcherBaseVTable<*const string, string>> =
    rt::Const::new(MatcherBaseVTable::<*const string, string> {
        match_and_explain: Some(MatcherBase::<*const string, string>::match_and_explain_impl_string_str),
        describe: Some(MatcherBase::<*const string, string>::describe_impl_by_pointer_string_str),
        get_describer: Some(MatcherBase::<*const string, string>::get_describer_impl_by_pointer_string_str),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_MUTRTCVOID: rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*const *mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*const *mut Node, *mut Node>::match_and_explain_impl_plain_mutrtcvoid),
        describe: Some(MatcherBase::<*const *mut Node, *mut Node>::describe_impl_mutrtcvoid),
        get_describer: Some(
            MatcherBase::<*const *mut Node, *mut Node>::get_describer_impl_by_pointer_node_matcher_base_mutrtcvoid,
        ),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_MATCHER_INTERFACE_3: rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*const *mut Node, *mut Node> {
        match_and_explain: Some(
            MatcherBase::<*const *mut Node, *mut Node>::match_and_explain_impl_matcher_interface_node,
        ),
        describe: Some(MatcherBase::<*const *mut Node, *mut Node>::describe_impl_by_pointer_node_matcher_base),
        get_describer: Some(
            MatcherBase::<*const *mut Node, *mut Node>::get_describer_impl_by_pointer_node_matcher_base,
        ),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const *mut Node>>>::destroy_with_shared_node,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_EQ_MATCHER_2: rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> =
    rt::Const::new(MatcherBaseVTable::<*const *mut Node, *mut Node> {
        match_and_explain: Some(MatcherBase::<*const *mut Node, *mut Node>::match_and_explain_impl_plain_node),
        describe: Some(
            MatcherBase::<*const *mut Node, *mut Node>::describe_impl_by_pointer_node_matcher_base_eq_matcher,
        ),
        get_describer: Some(
            MatcherBase::<*const *mut Node, *mut Node>::get_describer_impl_by_pointer_node_matcher_base_eq_matcher,
        ),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U32_BIT_MASK: rt::Const<MatcherBaseVTableU32> = rt::Const::new(MatcherBaseVTableU32 {
    match_and_explain: Some(MatcherBaseU32::match_and_explain_impl_matcher_interface_u32_bit_mask),
    describe: Some(MatcherBaseU32::describe_impl_by_pointer_u32_bit_mask),
    get_describer: Some(MatcherBaseU32::get_describer_impl_by_pointer_u32_bit_mask),
    shared_destroy: Some(SharedPayloadU32::destroy_with_shared_u32_bit_mask),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_TASK: rt::Const<MatcherBaseVTableTask> = rt::Const::new(MatcherBaseVTableTask {
    match_and_explain: Some(MatcherBaseTask::match_and_explain_impl_matcher_interface_task),
    describe: Some(MatcherBaseTask::describe_impl_by_pointer_task_matcher_base),
    get_describer: Some(MatcherBaseTask::get_describer_impl_by_pointer_task_matcher_base),
    shared_destroy: Some(SharedPayload::<UniquePtrTaskMatcherInterface>::destroy_with_shared_task),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_ANYTHING_MATCHER_TUPLE: rt::Const<MatcherBaseVTable<*const tuple_0, tuple_0>> =
    rt::Const::new(MatcherBaseVTable::<*const tuple_0, tuple_0> {
        match_and_explain: Some(MatcherBase::<*const tuple_0, tuple_0>::match_and_explain_impl_plain_anything_matcher),
        describe: Some(MatcherBase::<*const tuple_0, tuple_0>::describe_impl_by_pointer_tuple),
        get_describer: Some(MatcherBase::<*const tuple_0, tuple_0>::get_describer_impl_by_pointer_tuple),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_U16_EQ_MATCHER: rt::Const<MatcherBaseVTable<*const u16, u16>> =
    rt::Const::new(MatcherBaseVTable::<*const u16, u16> {
        match_and_explain: Some(MatcherBase::<*const u16, u16>::match_and_explain_impl_plain_u16),
        describe: Some(MatcherBase::<*const u16, u16>::describe_impl_by_pointer_u16_matcher_base),
        get_describer: Some(MatcherBase::<*const u16, u16>::get_describer_impl_by_pointer_u16_matcher_base),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_SMI: rt::Const<MatcherBaseVTable<*const TNode<Smi>, TNode<Smi>>> =
    rt::Const::new(MatcherBaseVTable::<*const TNode<Smi>, TNode<Smi>> {
        match_and_explain: Some(
            MatcherBase::<*const TNode<Smi>, TNode<Smi>>::match_and_explain_impl_matcher_interface_smi,
        ),
        describe: Some(MatcherBase::<*const TNode<Smi>, TNode<Smi>>::describe_impl_by_pointer_smi),
        get_describer: Some(MatcherBase::<*const TNode<Smi>, TNode<Smi>>::get_describer_impl_by_pointer_smi),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Smi>>>>::destroy_with_shared_smi,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_EXTERNAL_REFERENCE: rt::Const<MatcherBaseVTable<ExternalReference>> =
    rt::Const::new(MatcherBaseVTable::<ExternalReference, ExternalReference> {
        match_and_explain: Some(<MatcherBase<ExternalReference>>::match_and_explain_impl_plain_external_reference),
        describe: Some(<MatcherBase<ExternalReference>>::describe_impl_by_pointer_external_reference),
        get_describer: Some(<MatcherBase<ExternalReference>>::get_describer_impl_by_pointer_external_reference),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_USE_COUNTER_FEATURE_MAP: rt::Const<MatcherBaseVTable<*const MapI32UseCounterFeature, MapI32UseCounterFeature>> = rt::Const::new(MatcherBaseVTable::<*const MapI32UseCounterFeature, MapI32UseCounterFeature> { match_and_explain: Some(MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::match_and_explain_impl_matcher_interface_use_counter_feature), describe: Some(MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::describe_impl_by_pointer_use_counter_feature), get_describer: Some(MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::get_describer_impl_by_pointer_use_counter_feature), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const MapI32UseCounterFeature>>>::destroy_with_shared_use_counter_feature), _of: std::marker::PhantomData });

pub static V_TABLE_F32_EQ_MATCHER: rt::Const<MatcherBaseVTable<f32>> = rt::Const::new(MatcherBaseVTable::<f32, f32> {
    match_and_explain: Some(<MatcherBase<f32>>::match_and_explain_impl_plain_f32),
    describe: Some(<MatcherBase<f32>>::describe_impl_by_pointer_f32_eq_matcher),
    get_describer: Some(<MatcherBase<f32>>::get_describer_impl_by_pointer_f32_eq_matcher),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_F32_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<f32>> =
    rt::Const::new(MatcherBaseVTable::<f32, f32> {
        match_and_explain: Some(<MatcherBase<f32>>::match_and_explain_impl_matcher_interface_f32),
        describe: Some(<MatcherBase<f32>>::describe_impl_by_pointer_f32),
        get_describer: Some(<MatcherBase<f32>>::get_describer_impl_by_pointer_f32),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const f32>>>::destroy_with_shared_f32,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_NODE_INPUTS: rt::Const<MatcherBaseVTable<*const NodeInputs, NodeInputs>> = rt::Const::new(MatcherBaseVTable::<*const NodeInputs, NodeInputs> { match_and_explain: Some(MatcherBase::<*const NodeInputs, NodeInputs>::match_and_explain_impl_matcher_interface_node_inputs), describe: Some(MatcherBase::<*const NodeInputs, NodeInputs>::describe_impl_by_pointer_node_inputs), get_describer: Some(MatcherBase::<*const NodeInputs, NodeInputs>::get_describer_impl_by_pointer_node_inputs), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const NodeInputs>>>::destroy_with_shared_node_inputs), _of: std::marker::PhantomData });

pub static V_TABLE_ANYTHING_MATCHER_CALL_DESCRIPTOR: rt::Const<MatcherBaseVTable<*const CallDescriptor>> =
    rt::Const::new(MatcherBaseVTable::<*const CallDescriptor, *const CallDescriptor> {
        match_and_explain: Some(<MatcherBase<*const CallDescriptor>>::match_and_explain_impl_call_descriptor),
        describe: Some(<MatcherBase<*const CallDescriptor>>::describe_impl_by_pointer_call_descriptor),
        get_describer: Some(<MatcherBase<*const CallDescriptor>>::get_describer_impl_by_pointer_call_descriptor),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_ISOLATE_TUPLE_4: rt::Const<MatcherBaseVTableIsolate_2> =
    rt::Const::new(MatcherBaseVTableIsolate_2 {
        match_and_explain: Some(MatcherBaseIsolate_2::match_and_explain_impl_isolate_tuple),
        describe: Some(MatcherBaseIsolate_2::describe_impl_by_pointer_isolate),
        get_describer: Some(MatcherBaseIsolate_2::get_describer_impl_by_pointer_isolate),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_GC_CONFIG_TUPLE: rt::Const<MatcherBaseVTable<*const TupleGCConfig, TupleGCConfig>> =
    rt::Const::new(MatcherBaseVTable::<*const TupleGCConfig, TupleGCConfig> {
        match_and_explain: Some(
            MatcherBase::<*const TupleGCConfig, TupleGCConfig>::match_and_explain_impl_gc_config_tuple,
        ),
        describe: Some(MatcherBase::<*const TupleGCConfig, TupleGCConfig>::describe_impl_by_pointer_gc_config),
        get_describer: Some(
            MatcherBase::<*const TupleGCConfig, TupleGCConfig>::get_describer_impl_by_pointer_gc_config,
        ),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_EQ_MATCHER: rt::Const<MatcherBaseVTable<i32>> = rt::Const::new(MatcherBaseVTable::<i32, i32> {
    match_and_explain: Some(<MatcherBase<i32>>::match_and_explain_impl_plain_i32),
    describe: Some(<MatcherBase<i32>>::describe_impl_by_pointer_i32_eq_matcher),
    get_describer: Some(<MatcherBase<i32>>::get_describer_impl_by_pointer_i32_eq_matcher),
    shared_destroy: None,
    _of: std::marker::PhantomData,
});

pub static V_TABLE_INT_PTR_T_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<*const TNode<IntPtrT>, TNode<IntPtrT>>> = rt::Const::new(MatcherBaseVTable::<*const TNode<IntPtrT>, TNode<IntPtrT>> { match_and_explain: Some(MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::match_and_explain_impl_matcher_interface_int_ptr_t), describe: Some(MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::describe_impl_by_pointer_int_ptr_t), get_describer: Some(MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::get_describer_impl_by_pointer_int_ptr_t), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const TNode<IntPtrT>>>>::destroy_with_shared_int_ptr_t), _of: std::marker::PhantomData });

pub static V_TABLE_F64_MATCHER_INTERFACE_3: rt::Const<MatcherBaseVTable<*const f64, f64>> =
    rt::Const::new(MatcherBaseVTable::<*const f64, f64> {
        match_and_explain: Some(MatcherBase::<*const f64, f64>::match_and_explain_impl_matcher_interface_f64),
        describe: Some(MatcherBase::<*const f64, f64>::describe_impl_by_pointer_f64),
        get_describer: Some(MatcherBase::<*const f64, f64>::get_describer_impl_by_pointer_f64),
        shared_destroy: Some(
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const f64>>>::destroy_with_shared_f64,
        ),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_F64_EQ_MATCHER_2: rt::Const<MatcherBaseVTable<*const f64, f64>> =
    rt::Const::new(MatcherBaseVTable::<*const f64, f64> {
        match_and_explain: Some(MatcherBase::<*const f64, f64>::match_and_explain_impl_plain_f64),
        describe: Some(MatcherBase::<*const f64, f64>::describe_impl_by_pointer_f64_eq_matcher),
        get_describer: Some(MatcherBase::<*const f64, f64>::get_describer_impl_by_pointer_f64_eq_matcher),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_UINT32_T_MATCHER_INTERFACE: rt::Const<MatcherBaseVTable<*const TNode<Uint32T>, TNode<Uint32T>>> = rt::Const::new(MatcherBaseVTable::<*const TNode<Uint32T>, TNode<Uint32T>> { match_and_explain: Some(MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::match_and_explain_impl_matcher_interface_uint32_t), describe: Some(MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::describe_impl_by_pointer_uint32_t), get_describer: Some(MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::get_describer_impl_by_pointer_uint32_t), shared_destroy: Some(SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<*const TNode<Uint32T>>>>::destroy_with_shared_uint32_t), _of: std::marker::PhantomData });

pub static V_TABLE_NUMBER_OPERATION_HINT: rt::Const<MatcherBaseVTable<NumberOperationHint>> =
    rt::Const::new(MatcherBaseVTable::<NumberOperationHint, NumberOperationHint> {
        match_and_explain: Some(<MatcherBase<NumberOperationHint>>::match_and_explain_impl_plain_number_operation_hint),
        describe: Some(<MatcherBase<NumberOperationHint>>::describe_impl_by_pointer_number_operation_hint),
        get_describer: Some(<MatcherBase<NumberOperationHint>>::get_describer_impl_by_pointer_number_operation_hint),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_ANYTHING_MATCHER_F64: rt::Const<MatcherBaseVTable<*const TupleF64, TupleF64>> =
    rt::Const::new(MatcherBaseVTable::<*const TupleF64, TupleF64> {
        match_and_explain: Some(MatcherBase::<*const TupleF64, TupleF64>::match_and_explain_impl_f64),
        describe: Some(MatcherBase::<*const TupleF64, TupleF64>::describe_impl_by_pointer_f64_tuple),
        get_describer: Some(MatcherBase::<*const TupleF64, TupleF64>::get_describer_impl_by_pointer_f64_tuple),
        shared_destroy: None,
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_I32_SPAN_2: rt::Const<MatcherBaseVTableI32Span> = rt::Const::new(MatcherBaseVTableI32Span {
    match_and_explain: Some(MatcherBaseI32Span::match_and_explain_impl_matcher_interface_i32_span),
    describe: Some(MatcherBaseI32Span::describe_impl_by_pointer_i32_span),
    get_describer: Some(MatcherBaseI32Span::get_describer_impl_by_pointer_i32_span),
    shared_destroy: Some(SharedPayloadI32::destroy_with_shared_i32_span),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_U8_VECTOR: rt::Const<MatcherBaseVTableU8> = rt::Const::new(MatcherBaseVTableU8 {
    match_and_explain: Some(MatcherBaseU8::match_and_explain_impl_matcher_interface_u8),
    describe: Some(MatcherBaseU8::describe_impl_by_pointer_u8),
    get_describer: Some(MatcherBaseU8::get_describer_impl_by_pointer_u8),
    shared_destroy: Some(SharedPayload::<UniquePtrU8VectorMatcherInterface>::destroy_with_shared_u8),
    _of: std::marker::PhantomData,
});

/// An internal class for implementing Matcher<T>, which will derive
/// from it.  We put functionalities common to all Matcher<T>
/// specializations here to avoid code duplication.
pub static MATCHER_BASE_I8_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const *mut i8, *mut i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const *mut i8, *mut i8> {
            destroy: MatcherBase::<*const *mut i8, *mut i8>::destroy_i8,
            delete: |p0| unsafe {
                MatcherBase::<*const *mut i8, *mut i8>::destroy_i8(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const *mut i8, *mut i8>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const *mut i8, *mut i8>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_EMBEDDER_STACK_STATE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const EmbedderStackState, EmbedderStackState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const EmbedderStackState, EmbedderStackState> {
        destroy: MatcherBase::<*const EmbedderStackState, EmbedderStackState>::destroy_embedder_stack_state,
        delete: |p0| unsafe {
            MatcherBase::<*const EmbedderStackState, EmbedderStackState>::destroy_embedder_stack_state(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_to_by_pointer,
        describe_negation_to:
            MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_F64_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const f64, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const f64, f64> {
            destroy: MatcherBase::<*const f64, f64>::destroy_f64,
            delete: |p0| unsafe {
                MatcherBase::<*const f64, f64>::destroy_f64(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const f64, f64>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const f64, f64>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const i32, i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const i32, i32> {
            destroy: MatcherBase::<*const i32, i32>::destroy_i32,
            delete: |p0| unsafe {
                MatcherBase::<*const i32, i32>::destroy_i32(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const i32, i32>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const i32, i32>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_USE_COUNTER_FEATURE_MAP_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const MapI32UseCounterFeature, MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
        destroy:
            MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::destroy_use_counter_feature_map,
        delete: |p0| unsafe {
            MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::destroy_use_counter_feature_map(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::describe_to_by_pointer,
        describe_negation_to:
            MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_USE_COUNTER_FEATURE_PAIR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableUseCounterFeature>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableUseCounterFeature {
            destroy: MatcherBaseUseCounterFeature::destroy_use_counter_feature_pair,
            delete: |p0| unsafe {
                MatcherBaseUseCounterFeature::destroy_use_counter_feature_pair(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseUseCounterFeature::describe_to_by_pointer,
            describe_negation_to: MatcherBaseUseCounterFeature::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_SPAN_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableI32Span>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableI32Span {
            destroy: MatcherBaseI32Span::destroy_i32_span,
            delete: |p0| unsafe {
                MatcherBaseI32Span::destroy_i32_span(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseI32Span::describe_to_by_pointer,
            describe_negation_to: MatcherBaseI32Span::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_I32_SPAN_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const span<i32>, span<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const span<i32>, span<i32>> {
            destroy: MatcherBase::<*const span<i32>, span<i32>>::destroy_i32_span_2,
            delete: |p0| unsafe {
                MatcherBase::<*const span<i32>, span<i32>>::destroy_i32_span_2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const span<i32>, span<i32>>::describe_to_by_pointer_2,
            describe_negation_to: MatcherBase::<*const span<i32>, span<i32>>::describe_negation_to_by_pointer_2,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const tuple_0, tuple_0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const tuple_0, tuple_0> {
            destroy: MatcherBase::<*const tuple_0, tuple_0>::destroy_tuple,
            delete: |p0| unsafe {
                MatcherBase::<*const tuple_0, tuple_0>::destroy_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const tuple_0, tuple_0>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const tuple_0, tuple_0>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_EMBEDDER_STACK_STATE_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TupleEmbedderStackState, TupleEmbedderStackState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TupleEmbedderStackState, TupleEmbedderStackState> {
        destroy:
            MatcherBase::<*const TupleEmbedderStackState, TupleEmbedderStackState>::destroy_embedder_stack_state_tuple,
        delete: |p0| unsafe {
            MatcherBase::<*const TupleEmbedderStackState, TupleEmbedderStackState>::destroy_embedder_stack_state_tuple(
                p0,
            );
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TupleEmbedderStackState, TupleEmbedderStackState>::describe_to_by_pointer,
        describe_negation_to:
            MatcherBase::<*const TupleEmbedderStackState, TupleEmbedderStackState>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_GC_CONFIG_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TupleGCConfig, TupleGCConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TupleGCConfig, TupleGCConfig> {
        destroy: MatcherBase::<*const TupleGCConfig, TupleGCConfig>::destroy_gc_config_tuple,
        delete: |p0| unsafe {
            MatcherBase::<*const TupleGCConfig, TupleGCConfig>::destroy_gc_config_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TupleGCConfig, TupleGCConfig>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const TupleGCConfig, TupleGCConfig>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_F64_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const TupleF64, TupleF64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const TupleF64, TupleF64> {
            destroy: MatcherBase::<*const TupleF64, TupleF64>::destroy_f64_tuple,
            delete: |p0| unsafe {
                MatcherBase::<*const TupleF64, TupleF64>::destroy_f64_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const TupleF64, TupleF64>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const TupleF64, TupleF64>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_IDLE_TASK_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIdleTask>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableIdleTask {
            destroy: MatcherBaseIdleTask::destroy_idle_task_tuple,
            delete: |p0| unsafe {
                MatcherBaseIdleTask::destroy_idle_task_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseIdleTask::describe_to_by_pointer,
            describe_negation_to: MatcherBaseIdleTask::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_TASK_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableTaskTuple>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableTaskTuple {
            destroy: MatcherBaseTaskTuple::destroy_task_tuple,
            delete: |p0| unsafe {
                MatcherBaseTaskTuple::destroy_task_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseTaskTuple::describe_to_by_pointer,
            describe_negation_to: MatcherBaseTaskTuple::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_TASK_TUPLE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const TupleTask, TupleTask>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const TupleTask, TupleTask> {
            destroy: MatcherBase::<*const TupleTask, TupleTask>::destroy_task_tuple,
            delete: |p0| unsafe {
                MatcherBase::<*const TupleTask, TupleTask>::destroy_task_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const TupleTask, TupleTask>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const TupleTask, TupleTask>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_USIZE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const tuple_1_4, tuple_1_4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const tuple_1_4, tuple_1_4> {
            destroy: MatcherBase::<*const tuple_1_4, tuple_1_4>::destroy_usize_tuple,
            delete: |p0| unsafe {
                MatcherBase::<*const tuple_1_4, tuple_1_4>::destroy_usize_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const tuple_1_4, tuple_1_4>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const tuple_1_4, tuple_1_4>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TupleIsolateU32, TupleIsolateU32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TupleIsolateU32, TupleIsolateU32> {
        destroy: MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::destroy_isolate_tuple,
        delete: |p0| unsafe {
            MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::destroy_isolate_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_ISOLATE_TUPLE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIsolate>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableIsolate {
            destroy: MatcherBaseIsolate::destroy_isolate_tuple,
            delete: |p0| unsafe {
                MatcherBaseIsolate::destroy_isolate_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseIsolate::describe_to_by_pointer,
            describe_negation_to: MatcherBaseIsolate::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_TUPLE_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableIsolate_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableIsolate_2 {
            destroy: MatcherBaseIsolate_2::destroy_isolate_tuple,
            delete: |p0| unsafe {
                MatcherBaseIsolate_2::destroy_isolate_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseIsolate_2::describe_to_by_pointer,
            describe_negation_to: MatcherBaseIsolate_2::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_TUPLE_4_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> {
        destroy: MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::destroy_isolate_tuple,
        delete: |p0| unsafe {
            MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::destroy_isolate_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::describe_to_by_pointer,
        describe_negation_to:
            MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_FN_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TupleFnFunctionRef, TupleFnFunctionRef>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TupleFnFunctionRef, TupleFnFunctionRef> {
        destroy: MatcherBase::<*const TupleFnFunctionRef, TupleFnFunctionRef>::destroy_fn_tuple,
        delete: |p0| unsafe {
            MatcherBase::<*const TupleFnFunctionRef, TupleFnFunctionRef>::destroy_fn_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TupleFnFunctionRef, TupleFnFunctionRef>::describe_to_by_pointer,
        describe_negation_to:
            MatcherBase::<*const TupleFnFunctionRef, TupleFnFunctionRef>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_NODE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableNode>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableNode {
            destroy: MatcherBaseNode::destroy_node_tuple,
            delete: |p0| unsafe {
                MatcherBaseNode::destroy_node_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseNode::describe_to_by_pointer,
            describe_negation_to: MatcherBaseNode::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_TUPLE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableNode_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableNode_2 {
            destroy: MatcherBaseNode_2::destroy_node_tuple,
            delete: |p0| unsafe {
                MatcherBaseNode_2::destroy_node_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseNode_2::describe_to_by_pointer,
            describe_negation_to: MatcherBaseNode_2::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_TUPLE_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableNode_3>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableNode_3 {
            destroy: MatcherBaseNode_3::destroy_node_tuple,
            delete: |p0| unsafe {
                MatcherBaseNode_3::destroy_node_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseNode_3::describe_to_by_pointer,
            describe_negation_to: MatcherBaseNode_3::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_TUPLE_4_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>> {
        destroy: MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::destroy_node_tuple,
        delete: |p0| unsafe {
            MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::destroy_node_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::describe_to_by_pointer,
        describe_negation_to:
            MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_TASK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableTask>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtableTask {
        destroy: MatcherBaseTask::destroy_task,
        delete: |p0| unsafe {
            MatcherBaseTask::destroy_task(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBaseTask::describe_to_by_pointer,
        describe_negation_to: MatcherBaseTask::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_STRING_UNORDERED_SET_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const UnorderedSetString, UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const UnorderedSetString, UnorderedSetString> {
        destroy: MatcherBase::<*const UnorderedSetString, UnorderedSetString>::destroy_string_unordered_set,
        delete: |p0| unsafe {
            MatcherBase::<*const UnorderedSetString, UnorderedSetString>::destroy_string_unordered_set(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const UnorderedSetString, UnorderedSetString>::describe_to_by_pointer,
        describe_negation_to:
            MatcherBase::<*const UnorderedSetString, UnorderedSetString>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_I32_VECTOR_3_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableI32Vector>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableI32Vector {
            destroy: MatcherBaseI32Vector::destroy_i32_vector,
            delete: |p0| unsafe {
                MatcherBaseI32Vector::destroy_i32_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseI32Vector::describe_to_by_pointer,
            describe_negation_to: MatcherBaseI32Vector::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_STRING_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableString>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableString {
            destroy: MatcherBaseString::destroy_string_vector,
            delete: |p0| unsafe {
                MatcherBaseString::destroy_string_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseString::describe_to_by_pointer,
            describe_negation_to: MatcherBaseString::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U8_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableU8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableU8 {
            destroy: MatcherBaseU8::destroy_u8_vector,
            delete: |p0| unsafe {
                MatcherBaseU8::destroy_u8_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseU8::describe_to_by_pointer,
            describe_negation_to: MatcherBaseU8::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U16_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableU16>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableU16 {
            destroy: MatcherBaseU16::destroy_u16_vector,
            delete: |p0| unsafe {
                MatcherBaseU16::destroy_u16_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseU16::describe_to_by_pointer,
            describe_negation_to: MatcherBaseU16::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U8_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const u8, u8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const u8, u8> {
            destroy: MatcherBase::<*const u8, u8>::destroy_u8,
            delete: |p0| unsafe {
                MatcherBase::<*const u8, u8>::destroy_u8(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const u8, u8>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const u8, u8>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const u32, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const u32, u32> {
            destroy: MatcherBase::<*const u32, u32>::destroy_u32,
            delete: |p0| unsafe {
                MatcherBase::<*const u32, u32>::destroy_u32(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const u32, u32>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const u32, u32>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const [u32; 4], [u32; 4]>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const [u32; 4], [u32; 4]> {
            destroy: MatcherBase::<*const [u32; 4], [u32; 4]>::destroy_u32_array,
            delete: |p0| unsafe {
                MatcherBase::<*const [u32; 4], [u32; 4]>::destroy_u32_array(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const [u32; 4], [u32; 4]>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const [u32; 4], [u32; 4]>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_USIZE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const usize, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const usize, usize> {
            destroy: MatcherBase::<*const usize, usize>::destroy_usize,
            delete: |p0| unsafe {
                MatcherBase::<*const usize, usize>::destroy_usize(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const usize, usize>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const usize, usize>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U16_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const u16, u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const u16, u16> {
            destroy: MatcherBase::<*const u16, u16>::destroy_u16,
            delete: |p0| unsafe {
                MatcherBase::<*const u16, u16>::destroy_u16(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const u16, u16>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const u16, u16>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_VALUE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const Local<Value>, Local<Value>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const Local<Value>, Local<Value>> {
            destroy: MatcherBase::<*const Local<Value>, Local<Value>>::destroy_value,
            delete: |p0| unsafe {
                MatcherBase::<*const Local<Value>, Local<Value>>::destroy_value(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const Local<Value>, Local<Value>>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const Local<Value>, Local<Value>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_SOURCE_LOCATION_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const SourceLocation, SourceLocation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const SourceLocation, SourceLocation> {
        destroy: MatcherBase::<*const SourceLocation, SourceLocation>::destroy_source_location,
        delete: |p0| unsafe {
            MatcherBase::<*const SourceLocation, SourceLocation>::destroy_source_location(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const SourceLocation, SourceLocation>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const SourceLocation, SourceLocation>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_I32_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const ConstVector<i32>, ConstVector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const ConstVector<i32>, ConstVector<i32>> {
        destroy: MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::destroy_i32_vector,
        delete: |p0| unsafe {
            MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::destroy_i32_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_I32_VECTOR_2_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const Vector<i32>, Vector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const Vector<i32>, Vector<i32>> {
        destroy: MatcherBase::<*const Vector<i32>, Vector<i32>>::destroy_i32_vector,
        delete: |p0| unsafe {
            MatcherBase::<*const Vector<i32>, Vector<i32>>::destroy_i32_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const Vector<i32>, Vector<i32>>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const Vector<i32>, Vector<i32>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TNode<Context>, TNode<Context>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TNode<Context>, TNode<Context>> {
        destroy: MatcherBase::<*const TNode<Context>, TNode<Context>>::destroy_context,
        delete: |p0| unsafe {
            MatcherBase::<*const TNode<Context>, TNode<Context>>::destroy_context(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TNode<Context>, TNode<Context>>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const TNode<Context>, TNode<Context>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_INT32_T_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TNode<Int32T>, TNode<Int32T>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TNode<Int32T>, TNode<Int32T>> {
        destroy: MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::destroy_int32_t,
        delete: |p0| unsafe {
            MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::destroy_int32_t(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_INT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TNode<IntPtrT>, TNode<IntPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TNode<IntPtrT>, TNode<IntPtrT>> {
        destroy: MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::destroy_int_ptr_t,
        delete: |p0| unsafe {
            MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::destroy_int_ptr_t(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_OBJECT_T_NODE_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TNode<Object>, TNode<Object>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TNode<Object>, TNode<Object>> {
        destroy: MatcherBase::<*const TNode<Object>, TNode<Object>>::destroy_object_t_node,
        delete: |p0| unsafe {
            MatcherBase::<*const TNode<Object>, TNode<Object>>::destroy_object_t_node(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TNode<Object>, TNode<Object>>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const TNode<Object>, TNode<Object>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_SMI_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const TNode<Smi>, TNode<Smi>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const TNode<Smi>, TNode<Smi>> {
            destroy: MatcherBase::<*const TNode<Smi>, TNode<Smi>>::destroy_smi,
            delete: |p0| unsafe {
                MatcherBase::<*const TNode<Smi>, TNode<Smi>>::destroy_smi(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const TNode<Smi>, TNode<Smi>>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const TNode<Smi>, TNode<Smi>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_UINT32_T_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TNode<Uint32T>, TNode<Uint32T>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TNode<Uint32T>, TNode<Uint32T>> {
        destroy: MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::destroy_uint32_t,
        delete: |p0| unsafe {
            MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::destroy_uint32_t(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_UINT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TNode<UintPtrT>, TNode<UintPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TNode<UintPtrT>, TNode<UintPtrT>> {
        destroy: MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::destroy_uint_ptr_t,
        delete: |p0| unsafe {
            MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::destroy_uint_ptr_t(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_TRY_ABORT_RESULT_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const TryAbortResult, TryAbortResult>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const TryAbortResult, TryAbortResult> {
        destroy: MatcherBase::<*const TryAbortResult, TryAbortResult>::destroy_try_abort_result,
        delete: |p0| unsafe {
            MatcherBase::<*const TryAbortResult, TryAbortResult>::destroy_try_abort_result(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_BASIC_BLOCK_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const BasicBlockVector, BasicBlockVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const BasicBlockVector, BasicBlockVector> {
        destroy: MatcherBase::<*const BasicBlockVector, BasicBlockVector>::destroy_basic_block_vector,
        delete: |p0| unsafe {
            MatcherBase::<*const BasicBlockVector, BasicBlockVector>::destroy_basic_block_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const BasicBlockVector, BasicBlockVector>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const BasicBlockVector, BasicBlockVector>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_NODE_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const NodeVector, NodeVector>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const NodeVector, NodeVector> {
            destroy: MatcherBase::<*const NodeVector, NodeVector>::destroy_node_vector,
            delete: |p0| unsafe {
                MatcherBase::<*const NodeVector, NodeVector>::destroy_node_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const NodeVector, NodeVector>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const NodeVector, NodeVector>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_BASIC_BLOCK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const BasicBlock, BasicBlock>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const BasicBlock, BasicBlock> {
            destroy: MatcherBase::<*const BasicBlock, BasicBlock>::destroy_basic_block,
            delete: |p0| unsafe {
                MatcherBase::<*const BasicBlock, BasicBlock>::destroy_basic_block(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const BasicBlock, BasicBlock>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const BasicBlock, BasicBlock>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_CALL_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const CallDescriptor>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const CallDescriptor, *const CallDescriptor> {
            destroy: <MatcherBase<*const CallDescriptor>>::destroy_call_descriptor,
            delete: |p0| unsafe {
                <MatcherBase<*const CallDescriptor>>::destroy_call_descriptor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<*const CallDescriptor>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<*const CallDescriptor>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_INPUTS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const NodeInputs, NodeInputs>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const NodeInputs, NodeInputs> {
            destroy: MatcherBase::<*const NodeInputs, NodeInputs>::destroy_node_inputs,
            delete: |p0| unsafe {
                MatcherBase::<*const NodeInputs, NodeInputs>::destroy_node_inputs(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const NodeInputs, NodeInputs>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const NodeInputs, NodeInputs>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_USES_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const NodeUses, NodeUses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const NodeUses, NodeUses> {
            destroy: MatcherBase::<*const NodeUses, NodeUses>::destroy_node_uses,
            delete: |p0| unsafe {
                MatcherBase::<*const NodeUses, NodeUses>::destroy_node_uses(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const NodeUses, NodeUses>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const NodeUses, NodeUses>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_U32_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableU32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableU32 {
            destroy: MatcherBaseU32::destroy_u32_bit_mask,
            delete: |p0| unsafe {
                MatcherBaseU32::destroy_u32_bit_mask(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseU32::describe_to_by_pointer,
            describe_negation_to: MatcherBaseU32::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_USIZE_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableUsize>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableUsize {
            destroy: MatcherBaseUsize::destroy_usize_bit_mask,
            delete: |p0| unsafe {
                MatcherBaseUsize::destroy_usize_bit_mask(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseUsize::describe_to_by_pointer,
            describe_negation_to: MatcherBaseUsize::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_STATUS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const Status, Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const Status, Status> {
            destroy: MatcherBase::<*const Status, Status>::destroy_status,
            delete: |p0| unsafe {
                MatcherBase::<*const Status, Status>::destroy_status(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const Status, Status>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const Status, Status>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_EMBEDDER_STACK_STATE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<EmbedderStackState>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<EmbedderStackState, EmbedderStackState> {
            destroy: <MatcherBase<EmbedderStackState>>::destroy_embedder_stack_state,
            delete: |p0| unsafe {
                <MatcherBase<EmbedderStackState>>::destroy_embedder_stack_state(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<EmbedderStackState>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<EmbedderStackState>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_GC_CONFIG_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<GCConfig>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<GCConfig, GCConfig> {
            destroy: <MatcherBase<GCConfig>>::destroy_gc_config,
            delete: |p0| unsafe {
                <MatcherBase<GCConfig>>::destroy_gc_config(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<GCConfig>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<GCConfig>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_F64_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<f64, f64> {
        destroy: <MatcherBase<f64>>::destroy_f64,
        delete: |p0| unsafe {
            <MatcherBase<f64>>::destroy_f64(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<f64>>::describe_to_by_pointer,
        describe_negation_to: <MatcherBase<f64>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_F32_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<f32, f32> {
        destroy: <MatcherBase<f32>>::destroy_f32,
        delete: |p0| unsafe {
            <MatcherBase<f32>>::destroy_f32(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<f32>>::describe_to_by_pointer,
        describe_negation_to: <MatcherBase<f32>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_I32_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<i32, i32> {
        destroy: <MatcherBase<i32>>::destroy_i32,
        delete: |p0| unsafe {
            <MatcherBase<i32>>::destroy_i32(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<i32>>::describe_to_by_pointer,
        describe_negation_to: <MatcherBase<i32>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_ISIZE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<isize, isize> {
            destroy: <MatcherBase<isize>>::destroy_isize,
            delete: |p0| unsafe {
                <MatcherBase<isize>>::destroy_isize(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<isize>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<isize>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_IDLE_TASK_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<
        unique_ptr<IdleTask, default_delete<IdleTask>>,
        unique_ptr<IdleTask, default_delete<IdleTask>>,
    > {
        destroy: <MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>>::destroy_idle_task,
        delete: |p0| unsafe {
            <MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>>::destroy_idle_task(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>>::describe_to_by_pointer,
        describe_negation_to:
            <MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_TASK_TASK_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<unique_ptr<Task, default_delete<Task>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>> {
        destroy: <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::destroy_task,
        delete: |p0| unsafe {
            <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::destroy_task(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::describe_to_by_pointer,
        describe_negation_to: <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_U32_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<u32, u32> {
        destroy: <MatcherBase<u32>>::destroy_u32,
        delete: |p0| unsafe {
            <MatcherBase<u32>>::destroy_u32(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<u32>>::describe_to_by_pointer,
        describe_negation_to: <MatcherBase<u32>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_USIZE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<usize, usize> {
            destroy: <MatcherBase<usize>>::destroy_usize,
            delete: |p0| unsafe {
                <MatcherBase<usize>>::destroy_usize(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<usize>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<usize>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_ISOLATE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*mut Isolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*mut Isolate, *mut Isolate> {
            destroy: <MatcherBase<*mut Isolate>>::destroy_isolate,
            delete: |p0| unsafe {
                <MatcherBase<*mut Isolate>>::destroy_isolate(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<*mut Isolate>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<*mut Isolate>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_OBJECT_LOCAL_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Local<v8_object::Object>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<Local<v8_object::Object>, Local<v8_object::Object>> {
            destroy: <MatcherBase<Local<v8_object::Object>>>::destroy_object_local,
            delete: |p0| unsafe {
                <MatcherBase<Local<v8_object::Object>>>::destroy_object_local(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<Local<v8_object::Object>>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<Local<v8_object::Object>>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_SHARED_ARRAY_BUFFER_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<Local<SharedArrayBuffer>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>> {
        destroy: <MatcherBase<Local<SharedArrayBuffer>>>::destroy_shared_array_buffer,
        delete: |p0| unsafe {
            <MatcherBase<Local<SharedArrayBuffer>>>::destroy_shared_array_buffer(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<Local<SharedArrayBuffer>>>::describe_to_by_pointer,
        describe_negation_to: <MatcherBase<Local<SharedArrayBuffer>>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_FN_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<FunctionRef<unsafe fn(usize) -> bool>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<FunctionRef<unsafe fn(usize) -> bool>, FunctionRef<unsafe fn(usize) -> bool>> {
            destroy: <MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>>::destroy_fn,
            delete: |p0| unsafe {
                <MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>>::destroy_fn(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_EXTERNAL_REFERENCE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<ExternalReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<ExternalReference, ExternalReference> {
            destroy: <MatcherBase<ExternalReference>>::destroy_external_reference,
            delete: |p0| unsafe {
                <MatcherBase<ExternalReference>>::destroy_external_reference(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<ExternalReference>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<ExternalReference>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Handle<HeapObject>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<Handle<HeapObject>, Handle<HeapObject>> {
            destroy: <MatcherBase<Handle<HeapObject>>>::destroy_heap_object,
            delete: |p0| unsafe {
                <MatcherBase<Handle<HeapObject>>>::destroy_heap_object(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<Handle<HeapObject>>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<Handle<HeapObject>>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_MACHINE_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<MachineRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<MachineRepresentation, MachineRepresentation> {
        destroy: <MatcherBase<MachineRepresentation>>::destroy_machine_representation,
        delete: |p0| unsafe {
            <MatcherBase<MachineRepresentation>>::destroy_machine_representation(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<MachineRepresentation>>::describe_to_by_pointer,
        describe_negation_to: <MatcherBase<MachineRepresentation>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<MachineType, MachineType> {
            destroy: <MatcherBase<MachineType>>::destroy_machine_type,
            delete: |p0| unsafe {
                <MatcherBase<MachineType>>::destroy_machine_type(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<MachineType>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<MachineType>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_BASIC_BLOCK_PTR_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const *mut BasicBlock, *mut BasicBlock>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const *mut BasicBlock, *mut BasicBlock> {
        destroy: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::destroy_basic_block_ptr,
        delete: |p0| unsafe {
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::destroy_basic_block_ptr(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_CONTEXT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<ContextAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<ContextAccess, ContextAccess> {
            destroy: <MatcherBase<ContextAccess>>::destroy_context_access,
            delete: |p0| unsafe {
                <MatcherBase<ContextAccess>>::destroy_context_access(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<ContextAccess>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<ContextAccess>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_ELEMENT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<ElementAccess, ElementAccess> {
            destroy: <MatcherBase<ElementAccess>>::destroy_element_access,
            delete: |p0| unsafe {
                <MatcherBase<ElementAccess>>::destroy_element_access(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<ElementAccess>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<ElementAccess>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_FIELD_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<FieldAccess, FieldAccess> {
            destroy: <MatcherBase<FieldAccess>>::destroy_field_access,
            delete: |p0| unsafe {
                <MatcherBase<FieldAccess>>::destroy_field_access(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<FieldAccess>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<FieldAccess>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_IF_VALUE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<IfValueParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<IfValueParameters, IfValueParameters> {
            destroy: <MatcherBase<IfValueParameters>>::destroy_if_value_parameters,
            delete: |p0| unsafe {
                <MatcherBase<IfValueParameters>>::destroy_if_value_parameters(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<IfValueParameters>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<IfValueParameters>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*mut Node, *mut Node> {
            destroy: <MatcherBase<*mut Node>>::destroy_node,
            delete: |p0| unsafe {
                <MatcherBase<*mut Node>>::destroy_node(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<*mut Node>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<*mut Node>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NODE_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const *mut Node, *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const *mut Node, *mut Node> {
            destroy: MatcherBase::<*const *mut Node, *mut Node>::destroy_node,
            delete: |p0| unsafe {
                MatcherBase::<*const *mut Node, *mut Node>::destroy_node(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const *mut Node, *mut Node>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_NUMBER_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<NumberOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<NumberOperationHint, NumberOperationHint> {
            destroy: <MatcherBase<NumberOperationHint>>::destroy_number_operation_hint,
            delete: |p0| unsafe {
                <MatcherBase<NumberOperationHint>>::destroy_number_operation_hint(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<NumberOperationHint>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<NumberOperationHint>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_OBJECT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<ObjectAccess, ObjectAccess> {
            destroy: <MatcherBase<ObjectAccess>>::destroy_object_access,
            delete: |p0| unsafe {
                <MatcherBase<ObjectAccess>>::destroy_object_access(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<ObjectAccess>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<ObjectAccess>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_STACK_SLOT_REPRESENTATION_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<StackSlotRepresentation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<StackSlotRepresentation, StackSlotRepresentation> {
        destroy: <MatcherBase<StackSlotRepresentation>>::destroy_stack_slot_representation,
        delete: |p0| unsafe {
            <MatcherBase<StackSlotRepresentation>>::destroy_stack_slot_representation(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <MatcherBase<StackSlotRepresentation>>::describe_to_by_pointer,
        describe_negation_to: <MatcherBase<StackSlotRepresentation>>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_BASE_STORE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<StoreRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<StoreRepresentation, StoreRepresentation> {
            destroy: <MatcherBase<StoreRepresentation>>::destroy_store_representation,
            delete: |p0| unsafe {
                <MatcherBase<StoreRepresentation>>::destroy_store_representation(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<StoreRepresentation>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<StoreRepresentation>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_STATUS_2_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<Status, Status> {
            destroy: <MatcherBase<Status>>::destroy_status,
            delete: |p0| unsafe {
                <MatcherBase<Status>>::destroy_status(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<Status>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<Status>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

impl Matcher<*const *mut i8, *mut i8> {
    #[inline]
    pub unsafe fn destroy_i8(this: *mut Self) {
        MatcherBase::<*const *mut i8, *mut i8>::destroy_i8(this as *mut MatcherBase<*const *mut i8, *mut i8>);
    }

    /// Constructs a matcher from its implementation.
    #[inline]
    pub unsafe fn construct_from_i8(this: *mut Self, impl_: *const MatcherInterface<*const *mut i8>) {
        MatcherBase::<*const *mut i8, *mut i8>::construct(this as *mut MatcherBase<*const *mut i8, *mut i8>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_I8_VTABLE);
    }
}

impl Matcher<*const EmbedderStackState, EmbedderStackState> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const EmbedderStackState, EmbedderStackState>::new_copy(
                other as *const MatcherBase<*const EmbedderStackState, EmbedderStackState>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_EMBEDDER_STACK_STATE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_embedder_stack_state(this: *mut Self) {
        MatcherBase::<*const EmbedderStackState, EmbedderStackState>::destroy_embedder_stack_state(
            this as *mut MatcherBase<*const EmbedderStackState, EmbedderStackState>,
        );
    }

    /// NOLINT
    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<EmbedderStackState>) {
        MatcherBase::<*const EmbedderStackState, EmbedderStackState>::construct_from_m(
            this as *mut MatcherBase<*const EmbedderStackState, EmbedderStackState>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_EMBEDDER_STACK_STATE_VTABLE);
    }

    /// Implicit constructor here allows people to write
    /// EXPECT_CALL(foo, bar(5)) instead of EXPECT_CALL(foo, bar(Eq(5))) sometimes
    /// NOLINT
    /// Constructs a Matcher<T> from a 'value' of type T. The constructed
    /// matcher matches any value that's equal to 'value'.
    pub unsafe fn construct_from_value(this: *mut Self, value: EmbedderStackState) {
        *(this as *mut MatcherBase<*const EmbedderStackState, EmbedderStackState>) =
            MatcherBase::<*const EmbedderStackState, EmbedderStackState>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_EMBEDDER_STACK_STATE_VTABLE);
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
        MatcherBase::<*const f64, f64>::destroy_f64(this as *mut MatcherBase<*const f64, f64>);
    }

    #[inline]
    pub unsafe fn construct_from_f64(this: *mut Self, impl_: *const MatcherInterface<*const f64>) {
        MatcherBase::<*const f64, f64>::construct(this as *mut MatcherBase<*const f64, f64>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_F64_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<f64>) {
        MatcherBase::<*const f64, f64>::construct_from_m(this as *mut MatcherBase<*const f64, f64>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_F64_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: f64) {
        *(this as *mut MatcherBase<*const f64, f64>) = MatcherBase::<*const f64, f64>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_F64_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const i32, i32>::new_copy(other as *const MatcherBase<*const i32, i32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_I32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const i32, i32>::new_move(other as *mut MatcherBase<*const i32, i32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_I32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) {
        MatcherBase::<*const i32, i32>::destroy_i32(this as *mut MatcherBase<*const i32, i32>);
    }

    #[inline]
    pub unsafe fn construct_from_i32(this: *mut Self, impl_: *const MatcherInterface<*const i32>) {
        MatcherBase::<*const i32, i32>::construct(this as *mut MatcherBase<*const i32, i32>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_I32_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<i32>) {
        MatcherBase::<*const i32, i32>::construct_from_m(this as *mut MatcherBase<*const i32, i32>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_I32_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: i32) {
        *(this as *mut MatcherBase<*const i32, i32>) = MatcherBase::<*const i32, i32>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_I32_VTABLE);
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
        MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::destroy_use_counter_feature_map(
            this as *mut MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_use_counter_feature(
        this: *mut Self,
        impl_: *const MatcherInterface<*const MapI32UseCounterFeature>,
    ) {
        MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::construct(
            this as *mut MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_USE_COUNTER_FEATURE_MAP_VTABLE);
    }
}

impl MatcherUseCounterFeature {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBaseUseCounterFeature::new_move(other as *mut MatcherBaseUseCounterFeature),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_USE_COUNTER_FEATURE_PAIR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_use_counter_feature_pair(this: *mut Self) {
        MatcherBaseUseCounterFeature::destroy_use_counter_feature_pair(this as *mut MatcherBaseUseCounterFeature);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<pair<UseCounterFeature, i32>>) {
        MatcherBaseUseCounterFeature::construct_from_m(this as *mut MatcherBaseUseCounterFeature, m);
        (*this).base.base.vptr = rt::table!(MATCHER_USE_COUNTER_FEATURE_PAIR_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: pair<UseCounterFeature, i32>) {
        *(this as *mut MatcherBaseUseCounterFeature) = MatcherBaseUseCounterFeature::new();
        (*this).base.base.vptr = rt::table!(MATCHER_USE_COUNTER_FEATURE_PAIR_VTABLE);
        {
            let mut t = rt::room!(EqMatcher<pair<UseCounterFeature, i32>>);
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
    pub unsafe fn destroy_i32_span(this: *mut Self) {
        MatcherBaseI32Span::destroy_i32_span(this as *mut MatcherBaseI32Span);
    }

    #[inline]
    pub unsafe fn construct_from_i32_span(
        this: *mut Self,
        impl_: *const MatcherInterface<*const span<i32, *const i32>>,
    ) {
        MatcherBaseI32Span::construct(this as *mut MatcherBaseI32Span, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_I32_SPAN_VTABLE);
    }
}

impl Matcher<*const span<i32>, span<i32>> {
    #[inline]
    pub unsafe fn destroy_i32_span_2(this: *mut Self) {
        MatcherBase::<*const span<i32>, span<i32>>::destroy_i32_span_2(
            this as *mut MatcherBase<*const span<i32>, span<i32>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_i32_span_2(this: *mut Self, impl_: *const MatcherInterface<*const span<i32>>) {
        MatcherBase::<*const span<i32>, span<i32>>::construct_from_i32(
            this as *mut MatcherBase<*const span<i32>, span<i32>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_I32_SPAN_2_VTABLE);
    }
}

impl Matcher<*const tuple_0, tuple_0> {
    #[inline]
    pub unsafe fn destroy_tuple(this: *mut Self) {
        MatcherBase::<*const tuple_0, tuple_0>::destroy_tuple(this as *mut MatcherBase<*const tuple_0, tuple_0>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const tuple_0, tuple_0>::construct_from_m(this as *mut MatcherBase<*const tuple_0, tuple_0>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_TUPLE_VTABLE);
    }
}

impl Matcher<*const TupleGCConfig, TupleGCConfig> {
    #[inline]
    pub unsafe fn destroy_gc_config(this: *mut Self) {
        MatcherBase::<*const TupleGCConfig, TupleGCConfig>::destroy_gc_config_tuple(
            this as *mut MatcherBase<*const TupleGCConfig, TupleGCConfig>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const TupleGCConfig, TupleGCConfig>::construct_from_m(
            this as *mut MatcherBase<*const TupleGCConfig, TupleGCConfig>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_GC_CONFIG_TUPLE_VTABLE);
    }
}

impl Matcher<*const TupleF64, TupleF64> {
    #[inline]
    pub unsafe fn destroy_f64_tuple(this: *mut Self) {
        MatcherBase::<*const TupleF64, TupleF64>::destroy_f64_tuple(
            this as *mut MatcherBase<*const TupleF64, TupleF64>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const TupleF64, TupleF64>::construct_from_m(
            this as *mut MatcherBase<*const TupleF64, TupleF64>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_F64_TUPLE_VTABLE);
    }
}

impl MatcherTaskTuple {
    #[inline]
    pub unsafe fn destroy_task_tuple(this: *mut Self) {
        MatcherBaseTaskTuple::destroy_task_tuple(this as *mut MatcherBaseTaskTuple);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseTaskTuple::construct_from_m(this as *mut MatcherBaseTaskTuple, m);
        (*this).base.base.vptr = rt::table!(MATCHER_TASK_TUPLE_VTABLE);
    }
}

impl Matcher<*const tuple_1_4, tuple_1_4> {
    #[inline]
    pub unsafe fn destroy_usize_tuple(this: *mut Self) {
        MatcherBase::<*const tuple_1_4, tuple_1_4>::destroy_usize_tuple(
            this as *mut MatcherBase<*const tuple_1_4, tuple_1_4>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const tuple_1_4, tuple_1_4>::construct_from_m(
            this as *mut MatcherBase<*const tuple_1_4, tuple_1_4>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_USIZE_TUPLE_VTABLE);
    }
}

impl Matcher<*const TupleIsolateU32, TupleIsolateU32> {
    #[inline]
    pub unsafe fn destroy_isolate(this: *mut Self) {
        MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::destroy_isolate_tuple(
            this as *mut MatcherBase<*const TupleIsolateU32, TupleIsolateU32>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::construct_from_m(
            this as *mut MatcherBase<*const TupleIsolateU32, TupleIsolateU32>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_ISOLATE_TUPLE_VTABLE);
    }
}

impl MatcherIsolate {
    #[inline]
    pub unsafe fn destroy_isolate(this: *mut Self) {
        MatcherBaseIsolate::destroy_isolate_tuple(this as *mut MatcherBaseIsolate);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseIsolate::construct_from_m(this as *mut MatcherBaseIsolate, m);
        (*this).base.base.vptr = rt::table!(MATCHER_ISOLATE_TUPLE_2_VTABLE);
    }
}

impl MatcherIsolate_2 {
    #[inline]
    pub unsafe fn destroy_isolate(this: *mut Self) {
        MatcherBaseIsolate_2::destroy_isolate_tuple(this as *mut MatcherBaseIsolate_2);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseIsolate_2::construct_from_m(this as *mut MatcherBaseIsolate_2, m);
        (*this).base.base.vptr = rt::table!(MATCHER_ISOLATE_TUPLE_3_VTABLE);
    }
}

impl Matcher<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> {
    #[inline]
    pub unsafe fn destroy_isolate(this: *mut Self) {
        MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::destroy_isolate_tuple(
            this as *mut MatcherBase<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::construct_from_m(
            this as *mut MatcherBase<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_ISOLATE_TUPLE_4_VTABLE);
    }
}

impl MatcherNode_2 {
    #[inline]
    pub unsafe fn destroy_node_tuple(this: *mut Self) {
        MatcherBaseNode_2::destroy_node_tuple(this as *mut MatcherBaseNode_2);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseNode_2::construct_from_m(this as *mut MatcherBaseNode_2, m);
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_TUPLE_VTABLE);
    }
}

impl MatcherNode_3 {
    #[inline]
    pub unsafe fn destroy_node_tuple(this: *mut Self) {
        MatcherBaseNode_3::destroy_node_tuple(this as *mut MatcherBaseNode_3);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBaseNode_3::construct_from_m(this as *mut MatcherBaseNode_3, m);
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_TUPLE_2_VTABLE);
    }
}

impl Matcher<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>> {
    #[inline]
    pub unsafe fn destroy_node_tuple(this: *mut Self) {
        MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::destroy_node_tuple(
            this as *mut MatcherBase<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::construct_from_m(
            this as *mut MatcherBase<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_TUPLE_3_VTABLE);
    }
}

impl MatcherTask {
    #[inline]
    pub unsafe fn destroy_task(this: *mut Self) { MatcherBaseTask::destroy_task(this as *mut MatcherBaseTask); }

    #[inline]
    pub unsafe fn construct_from_task(
        this: *mut Self,
        impl_: *const MatcherInterface<*const unique_ptr<Task, default_delete<Task>>>,
    ) {
        MatcherBaseTask::construct(this as *mut MatcherBaseTask, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_TASK_VTABLE);
    }
}

impl Matcher<*const UnorderedSetString, UnorderedSetString> {
    #[inline]
    pub unsafe fn destroy_string_unordered_set(this: *mut Self) {
        MatcherBase::<*const UnorderedSetString, UnorderedSetString>::destroy_string_unordered_set(
            this as *mut MatcherBase<*const UnorderedSetString, UnorderedSetString>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_string_unordered_set(
        this: *mut Self,
        impl_: *const MatcherInterface<*const UnorderedSetString>,
    ) {
        MatcherBase::<*const UnorderedSetString, UnorderedSetString>::construct(
            this as *mut MatcherBase<*const UnorderedSetString, UnorderedSetString>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_UNORDERED_SET_VTABLE);
    }
}

impl MatcherI32Vector {
    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        MatcherBaseI32Vector::destroy_i32_vector(this as *mut MatcherBaseI32Vector);
    }

    #[inline]
    pub unsafe fn construct_from_i32_vector(
        this: *mut Self,
        impl_: *const MatcherInterface<*const vector<i32, allocator<i32>>>,
    ) {
        MatcherBaseI32Vector::construct(this as *mut MatcherBaseI32Vector, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_I32_VECTOR_3_VTABLE);
    }
}

impl MatcherStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        MatcherBaseString::destroy_string_vector(this as *mut MatcherBaseString);
    }

    #[inline]
    pub unsafe fn construct_from_string_vector(
        this: *mut Self,
        impl_: *const MatcherInterface<*const vector<string, allocator<string>>>,
    ) {
        MatcherBaseString::construct(this as *mut MatcherBaseString, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VECTOR_VTABLE);
    }
}

impl MatcherU8 {
    #[inline]
    pub unsafe fn destroy_u8_vector(this: *mut Self) { MatcherBaseU8::destroy_u8_vector(this as *mut MatcherBaseU8); }

    #[inline]
    pub unsafe fn construct_from_u8(this: *mut Self, impl_: *const MatcherInterface<*const vector<u8, allocator<u8>>>) {
        MatcherBaseU8::construct(this as *mut MatcherBaseU8, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_U8_VECTOR_VTABLE);
    }
}

impl MatcherU16 {
    #[inline]
    pub unsafe fn destroy_u16_vector(this: *mut Self) {
        MatcherBaseU16::destroy_u16_vector(this as *mut MatcherBaseU16);
    }

    #[inline]
    pub unsafe fn construct_from_u16(
        this: *mut Self,
        impl_: *const MatcherInterface<*const vector<u16, allocator<u16>>>,
    ) {
        MatcherBaseU16::construct(this as *mut MatcherBaseU16, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_U16_VECTOR_VTABLE);
    }
}

impl Matcher<*const u8, u8> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u8, u8>::new_copy(other as *const MatcherBase<*const u8, u8>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_U8_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u8, u8>::new_move(other as *mut MatcherBase<*const u8, u8>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_U8_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_u8(this: *mut Self) {
        MatcherBase::<*const u8, u8>::destroy_u8(this as *mut MatcherBase<*const u8, u8>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u8>) {
        MatcherBase::<*const u8, u8>::construct_from_m(this as *mut MatcherBase<*const u8, u8>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_U8_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: u8) {
        *(this as *mut MatcherBase<*const u8, u8>) = MatcherBase::<*const u8, u8>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_U8_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u32, u32>::new_copy(other as *const MatcherBase<*const u32, u32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_U32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u32, u32>::new_move(other as *mut MatcherBase<*const u32, u32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_U32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_u32(this: *mut Self) {
        MatcherBase::<*const u32, u32>::destroy_u32(this as *mut MatcherBase<*const u32, u32>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u32>) {
        MatcherBase::<*const u32, u32>::construct_from_m(this as *mut MatcherBase<*const u32, u32>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_U32_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: u32) {
        *(this as *mut MatcherBase<*const u32, u32>) = MatcherBase::<*const u32, u32>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_U32_VTABLE);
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

impl Matcher<*const [u32; 4], [u32; 4]> {
    #[inline]
    pub unsafe fn destroy_u32_array(this: *mut Self) {
        MatcherBase::<*const [u32; 4], [u32; 4]>::destroy_u32_array(
            this as *mut MatcherBase<*const [u32; 4], [u32; 4]>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_u32_array(this: *mut Self, impl_: *const MatcherInterface<*const [u32; 4]>) {
        MatcherBase::<*const [u32; 4], [u32; 4]>::construct(this as *mut MatcherBase<*const [u32; 4], [u32; 4]>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_U32_ARRAY_VTABLE);
    }
}

impl Matcher<*const usize, usize> {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        MatcherBase::<*const usize, usize>::destroy_usize(this as *mut MatcherBase<*const usize, usize>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const EqMatcher<u32>) {
        MatcherBase::<*const usize, usize>::construct_from_m(this as *mut MatcherBase<*const usize, usize>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_USIZE_VTABLE);
    }
}

impl Matcher<*const u16, u16> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const u16, u16>::new_move(other as *mut MatcherBase<*const u16, u16>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_U16_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_u16(this: *mut Self) {
        MatcherBase::<*const u16, u16>::destroy_u16(this as *mut MatcherBase<*const u16, u16>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u16>) {
        MatcherBase::<*const u16, u16>::construct_from_m(this as *mut MatcherBase<*const u16, u16>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_U16_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: u16) {
        *(this as *mut MatcherBase<*const u16, u16>) = MatcherBase::<*const u16, u16>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_U16_VTABLE);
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

impl Matcher<*const Local<Value>, Local<Value>> {
    #[inline]
    pub unsafe fn destroy_value(this: *mut Self) {
        MatcherBase::<*const Local<Value>, Local<Value>>::destroy_value(
            this as *mut MatcherBase<*const Local<Value>, Local<Value>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_value(this: *mut Self, impl_: *const MatcherInterface<*const Local<Value>>) {
        MatcherBase::<*const Local<Value>, Local<Value>>::construct(
            this as *mut MatcherBase<*const Local<Value>, Local<Value>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_VALUE_VTABLE);
    }
}

impl Matcher<*const SourceLocation, SourceLocation> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const SourceLocation, SourceLocation>::new_copy(
                other as *const MatcherBase<*const SourceLocation, SourceLocation>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_SOURCE_LOCATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const SourceLocation, SourceLocation>::new_move(
                other as *mut MatcherBase<*const SourceLocation, SourceLocation>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_SOURCE_LOCATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_source_location(this: *mut Self) {
        MatcherBase::<*const SourceLocation, SourceLocation>::destroy_source_location(
            this as *mut MatcherBase<*const SourceLocation, SourceLocation>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        MatcherBase::<*const SourceLocation, SourceLocation>::construct_from_m(
            this as *mut MatcherBase<*const SourceLocation, SourceLocation>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_SOURCE_LOCATION_VTABLE);
    }
}

impl Matcher<*const ConstVector<i32>, ConstVector<i32>> {
    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::destroy_i32_vector(
            this as *mut MatcherBase<*const ConstVector<i32>, ConstVector<i32>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_i32_vector(this: *mut Self, impl_: *const MatcherInterface<*const ConstVector<i32>>) {
        MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::construct(
            this as *mut MatcherBase<*const ConstVector<i32>, ConstVector<i32>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_I32_VECTOR_VTABLE);
    }
}

impl Matcher<*const Vector<i32>, Vector<i32>> {
    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        MatcherBase::<*const Vector<i32>, Vector<i32>>::destroy_i32_vector(
            this as *mut MatcherBase<*const Vector<i32>, Vector<i32>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_i32_vector(this: *mut Self, impl_: *const MatcherInterface<*const Vector<i32>>) {
        MatcherBase::<*const Vector<i32>, Vector<i32>>::construct(
            this as *mut MatcherBase<*const Vector<i32>, Vector<i32>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_I32_VECTOR_2_VTABLE);
    }
}

impl Matcher<*const TNode<Context>, TNode<Context>> {
    #[inline]
    pub unsafe fn destroy_context(this: *mut Self) {
        MatcherBase::<*const TNode<Context>, TNode<Context>>::destroy_context(
            this as *mut MatcherBase<*const TNode<Context>, TNode<Context>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_context(this: *mut Self, impl_: *const MatcherInterface<*const TNode<Context>>) {
        MatcherBase::<*const TNode<Context>, TNode<Context>>::construct(
            this as *mut MatcherBase<*const TNode<Context>, TNode<Context>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_CONTEXT_VTABLE);
    }
}

impl Matcher<*const TNode<Int32T>, TNode<Int32T>> {
    #[inline]
    pub unsafe fn destroy_int32_t(this: *mut Self) {
        MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::destroy_int32_t(
            this as *mut MatcherBase<*const TNode<Int32T>, TNode<Int32T>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_int32_t(this: *mut Self, impl_: *const MatcherInterface<*const TNode<Int32T>>) {
        MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::construct(
            this as *mut MatcherBase<*const TNode<Int32T>, TNode<Int32T>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_INT32_T_VTABLE);
    }
}

impl Matcher<*const TNode<IntPtrT>, TNode<IntPtrT>> {
    #[inline]
    pub unsafe fn destroy_int_ptr_t(this: *mut Self) {
        MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::destroy_int_ptr_t(
            this as *mut MatcherBase<*const TNode<IntPtrT>, TNode<IntPtrT>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_int_ptr_t(this: *mut Self, impl_: *const MatcherInterface<*const TNode<IntPtrT>>) {
        MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::construct(
            this as *mut MatcherBase<*const TNode<IntPtrT>, TNode<IntPtrT>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_INT_PTR_T_VTABLE);
    }
}

impl Matcher<*const TNode<Object>, TNode<Object>> {
    #[inline]
    pub unsafe fn destroy_object(this: *mut Self) {
        MatcherBase::<*const TNode<Object>, TNode<Object>>::destroy_object_t_node(
            this as *mut MatcherBase<*const TNode<Object>, TNode<Object>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_object(this: *mut Self, impl_: *const MatcherInterface<*const TNode<Object>>) {
        MatcherBase::<*const TNode<Object>, TNode<Object>>::construct(
            this as *mut MatcherBase<*const TNode<Object>, TNode<Object>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_OBJECT_T_NODE_VTABLE);
    }
}

impl Matcher<*const TNode<Smi>, TNode<Smi>> {
    #[inline]
    pub unsafe fn destroy_smi(this: *mut Self) {
        MatcherBase::<*const TNode<Smi>, TNode<Smi>>::destroy_smi(
            this as *mut MatcherBase<*const TNode<Smi>, TNode<Smi>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_smi(this: *mut Self, impl_: *const MatcherInterface<*const TNode<Smi>>) {
        MatcherBase::<*const TNode<Smi>, TNode<Smi>>::construct(
            this as *mut MatcherBase<*const TNode<Smi>, TNode<Smi>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_SMI_VTABLE);
    }
}

impl Matcher<*const TNode<Uint32T>, TNode<Uint32T>> {
    #[inline]
    pub unsafe fn destroy_uint32_t(this: *mut Self) {
        MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::destroy_uint32_t(
            this as *mut MatcherBase<*const TNode<Uint32T>, TNode<Uint32T>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_uint32_t(this: *mut Self, impl_: *const MatcherInterface<*const TNode<Uint32T>>) {
        MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::construct(
            this as *mut MatcherBase<*const TNode<Uint32T>, TNode<Uint32T>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_UINT32_T_VTABLE);
    }
}

impl Matcher<*const TNode<UintPtrT>, TNode<UintPtrT>> {
    #[inline]
    pub unsafe fn destroy_uint_ptr_t(this: *mut Self) {
        MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::destroy_uint_ptr_t(
            this as *mut MatcherBase<*const TNode<UintPtrT>, TNode<UintPtrT>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_uint_ptr_t(this: *mut Self, impl_: *const MatcherInterface<*const TNode<UintPtrT>>) {
        MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::construct(
            this as *mut MatcherBase<*const TNode<UintPtrT>, TNode<UintPtrT>>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_UINT_PTR_T_VTABLE);
    }
}

impl Matcher<*const TryAbortResult, TryAbortResult> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const TryAbortResult, TryAbortResult>::new_move(
                other as *mut MatcherBase<*const TryAbortResult, TryAbortResult>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_TRY_ABORT_RESULT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_try_abort_result(this: *mut Self) {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::destroy_try_abort_result(
            this as *mut MatcherBase<*const TryAbortResult, TryAbortResult>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_try_abort_result(
        this: *mut Self,
        impl_: *const MatcherInterface<*const TryAbortResult>,
    ) {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::construct(
            this as *mut MatcherBase<*const TryAbortResult, TryAbortResult>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_TRY_ABORT_RESULT_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const EqMatcher<TryAbortResult>) {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::construct_from_m(
            this as *mut MatcherBase<*const TryAbortResult, TryAbortResult>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_TRY_ABORT_RESULT_VTABLE);
    }
}

impl Matcher<*const BasicBlockVector, BasicBlockVector> {
    #[inline]
    pub unsafe fn destroy_basic_block_vector(this: *mut Self) {
        MatcherBase::<*const BasicBlockVector, BasicBlockVector>::destroy_basic_block_vector(
            this as *mut MatcherBase<*const BasicBlockVector, BasicBlockVector>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_basic_block_vector(
        this: *mut Self,
        impl_: *const MatcherInterface<*const BasicBlockVector>,
    ) {
        MatcherBase::<*const BasicBlockVector, BasicBlockVector>::construct(
            this as *mut MatcherBase<*const BasicBlockVector, BasicBlockVector>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_BASIC_BLOCK_VECTOR_VTABLE);
    }
}

impl Matcher<*const NodeVector, NodeVector> {
    #[inline]
    pub unsafe fn destroy_node_vector(this: *mut Self) {
        MatcherBase::<*const NodeVector, NodeVector>::destroy_node_vector(
            this as *mut MatcherBase<*const NodeVector, NodeVector>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_node_vector(this: *mut Self, impl_: *const MatcherInterface<*const NodeVector>) {
        MatcherBase::<*const NodeVector, NodeVector>::construct(
            this as *mut MatcherBase<*const NodeVector, NodeVector>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_VECTOR_VTABLE);
    }
}

impl Matcher<*const BasicBlock, BasicBlock> {
    #[inline]
    pub unsafe fn destroy_basic_block(this: *mut Self) {
        MatcherBase::<*const BasicBlock, BasicBlock>::destroy_basic_block(
            this as *mut MatcherBase<*const BasicBlock, BasicBlock>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_basic_block(this: *mut Self, impl_: *const MatcherInterface<*const BasicBlock>) {
        MatcherBase::<*const BasicBlock, BasicBlock>::construct(
            this as *mut MatcherBase<*const BasicBlock, BasicBlock>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_BASIC_BLOCK_VTABLE);
    }
}

impl Matcher<*const CallDescriptor> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*const CallDescriptor>>::new_copy(other as *const MatcherBase<*const CallDescriptor>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CALL_DESCRIPTOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_call_descriptor(this: *mut Self) {
        <MatcherBase<*const CallDescriptor>>::destroy_call_descriptor(this as *mut MatcherBase<*const CallDescriptor>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        <MatcherBase<*const CallDescriptor>>::construct_from_m(this as *mut MatcherBase<*const CallDescriptor>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_CALL_DESCRIPTOR_VTABLE);
    }
}

impl Matcher<*const NodeInputs, NodeInputs> {
    #[inline]
    pub unsafe fn destroy_node_inputs(this: *mut Self) {
        MatcherBase::<*const NodeInputs, NodeInputs>::destroy_node_inputs(
            this as *mut MatcherBase<*const NodeInputs, NodeInputs>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_node_inputs(this: *mut Self, impl_: *const MatcherInterface<*const NodeInputs>) {
        MatcherBase::<*const NodeInputs, NodeInputs>::construct(
            this as *mut MatcherBase<*const NodeInputs, NodeInputs>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_INPUTS_VTABLE);
    }
}

impl Matcher<*const NodeUses, NodeUses> {
    #[inline]
    pub unsafe fn destroy_node_uses(this: *mut Self) {
        MatcherBase::<*const NodeUses, NodeUses>::destroy_node_uses(
            this as *mut MatcherBase<*const NodeUses, NodeUses>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_node_uses(this: *mut Self, impl_: *const MatcherInterface<*const NodeUses>) {
        MatcherBase::<*const NodeUses, NodeUses>::construct(this as *mut MatcherBase<*const NodeUses, NodeUses>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_USES_VTABLE);
    }
}

impl MatcherU32 {
    #[inline]
    pub unsafe fn destroy_u32_bit_mask(this: *mut Self) {
        MatcherBaseU32::destroy_u32_bit_mask(this as *mut MatcherBaseU32);
    }

    #[inline]
    pub unsafe fn construct_from_u32_bit_mask(
        this: *mut Self,
        impl_: *const MatcherInterface<*const BitMask<u32, 16>>,
    ) {
        MatcherBaseU32::construct(this as *mut MatcherBaseU32, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_U32_BIT_MASK_VTABLE);
    }
}

impl MatcherUsize {
    #[inline]
    pub unsafe fn destroy_usize_bit_mask(this: *mut Self) {
        MatcherBaseUsize::destroy_usize_bit_mask(this as *mut MatcherBaseUsize);
    }

    #[inline]
    pub unsafe fn construct_from_usize(this: *mut Self, impl_: *const MatcherInterface<*const BitMask<usize, 8, 3>>) {
        MatcherBaseUsize::construct(this as *mut MatcherBaseUsize, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_USIZE_BIT_MASK_VTABLE);
    }
}

impl Matcher<*const Status, Status> {
    #[inline]
    pub unsafe fn destroy_status(this: *mut Self) {
        MatcherBase::<*const Status, Status>::destroy_status(this as *mut MatcherBase<*const Status, Status>);
    }

    #[inline]
    pub unsafe fn construct_from_status(this: *mut Self, impl_: *const MatcherInterface<*const Status>) {
        MatcherBase::<*const Status, Status>::construct(this as *mut MatcherBase<*const Status, Status>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_STATUS_VTABLE);
    }
}

impl Matcher<EmbedderStackState> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<EmbedderStackState>>::new_copy(other as *const MatcherBase<EmbedderStackState>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_EMBEDDER_STACK_STATE_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<EmbedderStackState>>::destroy_embedder_stack_state(this as *mut MatcherBase<EmbedderStackState>);
    }
}

impl Matcher<GCConfig> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<GCConfig>>::new_copy(other as *const MatcherBase<GCConfig>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_GC_CONFIG_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<GCConfig>>::new_move(other as *mut MatcherBase<GCConfig>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_GC_CONFIG_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<GCConfig>>::destroy_gc_config(this as *mut MatcherBase<GCConfig>);
    }

    #[inline]
    pub unsafe fn construct_from_gc_config(this: *mut Self, impl_: *const MatcherInterface<*const GCConfig>) {
        <MatcherBase<GCConfig>>::construct(this as *mut MatcherBase<GCConfig>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_GC_CONFIG_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        <MatcherBase<GCConfig>>::construct_from_m(this as *mut MatcherBase<GCConfig>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_GC_CONFIG_VTABLE);
    }
}

impl Matcher<f64> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<f64>>::new_copy(other as *const MatcherBase<f64>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_F64_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this =
            Self { base: <MatcherBase<f64>>::new_move(other as *mut MatcherBase<f64>), _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(MATCHER_F64_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <MatcherBase<f64>>::destroy_f64(this as *mut MatcherBase<f64>); }

    #[inline]
    pub unsafe fn construct_from_f64(this: *mut Self, impl_: *const MatcherInterface<*const f64>) {
        <MatcherBase<f64>>::construct::<*const f64>(this as *mut MatcherBase<f64>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_F64_2_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_from_as(this: *mut Self, impl_: *const MatcherInterface<f64>) {
        <MatcherBase<f64>>::construct::<f64>(this as *mut MatcherBase<f64>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_F64_2_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<f64>) {
        <MatcherBase<f64>>::construct_from_m(this as *mut MatcherBase<f64>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_F64_2_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: f64) {
        *(this as *mut MatcherBase<f64>) = <MatcherBase<f64>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_F64_2_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<f32>>::new_copy(other as *const MatcherBase<f32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_F32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <MatcherBase<f32>>::destroy_f32(this as *mut MatcherBase<f32>); }

    #[inline]
    pub unsafe fn construct_from_f32(this: *mut Self, impl_: *const MatcherInterface<*const f32>) {
        <MatcherBase<f32>>::construct(this as *mut MatcherBase<f32>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_F32_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<f32>) {
        <MatcherBase<f32>>::construct_from_m(this as *mut MatcherBase<f32>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_F32_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: f32) {
        *(this as *mut MatcherBase<f32>) = <MatcherBase<f32>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_F32_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<i32>>::new_copy(other as *const MatcherBase<i32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_I32_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <MatcherBase<i32>>::destroy_i32(this as *mut MatcherBase<i32>); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<i32>) {
        <MatcherBase<i32>>::construct_from_m(this as *mut MatcherBase<i32>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_I32_2_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: i32) {
        *(this as *mut MatcherBase<i32>) = <MatcherBase<i32>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_I32_2_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<isize>>::new_copy(other as *const MatcherBase<isize>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_ISIZE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <MatcherBase<isize>>::destroy_isize(this as *mut MatcherBase<isize>); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<isize>) {
        <MatcherBase<isize>>::construct_from_m(this as *mut MatcherBase<isize>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_ISIZE_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: isize) {
        *(this as *mut MatcherBase<isize>) = <MatcherBase<isize>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_ISIZE_VTABLE);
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

impl Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>>::new_copy(
                other as *const MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_IDLE_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>>::destroy_idle_task(
            this as *mut MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>,
        );
    }
}

impl Matcher<unique_ptr<Task, default_delete<Task>>> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::new_copy(
                other as *const MatcherBase<unique_ptr<Task, default_delete<Task>>>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_TASK_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::new_move(
                other as *mut MatcherBase<unique_ptr<Task, default_delete<Task>>>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_TASK_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::destroy_task(
            this as *mut MatcherBase<unique_ptr<Task, default_delete<Task>>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::construct_from_m(
            this as *mut MatcherBase<unique_ptr<Task, default_delete<Task>>>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_TASK_TASK_VTABLE);
    }
}

impl Matcher<u32> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<u32>>::new_copy(other as *const MatcherBase<u32>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_U32_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this =
            Self { base: <MatcherBase<u32>>::new_move(other as *mut MatcherBase<u32>), _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(MATCHER_U32_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <MatcherBase<u32>>::destroy_u32(this as *mut MatcherBase<u32>); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<u32>) {
        <MatcherBase<u32>>::construct_from_m(this as *mut MatcherBase<u32>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_U32_2_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: u32) {
        *(this as *mut MatcherBase<u32>) = <MatcherBase<u32>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_U32_2_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<usize>>::new_copy(other as *const MatcherBase<usize>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_USIZE_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<usize>>::new_move(other as *mut MatcherBase<usize>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_USIZE_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <MatcherBase<usize>>::destroy_usize(this as *mut MatcherBase<usize>); }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<usize>) {
        <MatcherBase<usize>>::construct_from_m(this as *mut MatcherBase<usize>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_USIZE_2_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: usize) {
        *(this as *mut MatcherBase<usize>) = <MatcherBase<usize>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_USIZE_2_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*mut Isolate>>::new_copy(other as *const MatcherBase<*mut Isolate>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_ISOLATE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*mut Isolate>>::new_move(other as *mut MatcherBase<*mut Isolate>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_ISOLATE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<*mut Isolate>>::destroy_isolate(this as *mut MatcherBase<*mut Isolate>);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: *mut Isolate) {
        *(this as *mut MatcherBase<*mut Isolate>) = <MatcherBase<*mut Isolate>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_ISOLATE_VTABLE);
        {
            let mut t = rt::room!(EqMatcher<*mut Isolate>);
            rt::temp!(t_2, Self);
            Self::construct_from_m::<
                *mut EqMatcher<*mut Isolate>,
                EqMatcher<*mut Isolate>,
                MatcherBaseValuePolicy<*mut Isolate, EqMatcher<*mut Isolate>>,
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Local<v8_object::Object>>>::new_copy(
                other as *const MatcherBase<Local<v8_object::Object>>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_OBJECT_LOCAL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Local<v8_object::Object>>>::new_move(
                other as *mut MatcherBase<Local<v8_object::Object>>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_OBJECT_LOCAL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<Local<v8_object::Object>>>::destroy_object_local(
            this as *mut MatcherBase<Local<v8_object::Object>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *const AnythingMatcher) {
        <MatcherBase<Local<v8_object::Object>>>::construct_from_m(
            this as *mut MatcherBase<Local<v8_object::Object>>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_OBJECT_LOCAL_VTABLE);
    }
}

impl Matcher<Local<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Local<SharedArrayBuffer>>>::new_copy(
                other as *const MatcherBase<Local<SharedArrayBuffer>>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_SHARED_ARRAY_BUFFER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Local<SharedArrayBuffer>>>::new_move(
                other as *mut MatcherBase<Local<SharedArrayBuffer>>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_SHARED_ARRAY_BUFFER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<Local<SharedArrayBuffer>>>::destroy_shared_array_buffer(
            this as *mut MatcherBase<Local<SharedArrayBuffer>>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<Local<SharedArrayBuffer>>) {
        <MatcherBase<Local<SharedArrayBuffer>>>::construct_from_m(
            this as *mut MatcherBase<Local<SharedArrayBuffer>>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_SHARED_ARRAY_BUFFER_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: Local<SharedArrayBuffer>) {
        *(this as *mut MatcherBase<Local<SharedArrayBuffer>>) = <MatcherBase<Local<SharedArrayBuffer>>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_SHARED_ARRAY_BUFFER_VTABLE);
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

impl Matcher<FunctionRef<unsafe fn(usize) -> bool>> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>>::new_copy(
                other as *const MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_FN_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>>::destroy_fn(
            this as *mut MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>,
        );
    }
}

impl Matcher<ExternalReference> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<ExternalReference>>::new_copy(other as *const MatcherBase<ExternalReference>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_EXTERNAL_REFERENCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<ExternalReference>>::destroy_external_reference(this as *mut MatcherBase<ExternalReference>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<ExternalReference>) {
        <MatcherBase<ExternalReference>>::construct_from_m(this as *mut MatcherBase<ExternalReference>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_EXTERNAL_REFERENCE_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: ExternalReference) {
        *(this as *mut MatcherBase<ExternalReference>) = <MatcherBase<ExternalReference>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_EXTERNAL_REFERENCE_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Handle<HeapObject>>>::new_copy(other as *const MatcherBase<Handle<HeapObject>>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_HEAP_OBJECT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<Handle<HeapObject>>>::destroy_heap_object(this as *mut MatcherBase<Handle<HeapObject>>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<Handle<HeapObject>>) {
        <MatcherBase<Handle<HeapObject>>>::construct_from_m(this as *mut MatcherBase<Handle<HeapObject>>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_HEAP_OBJECT_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: Handle<HeapObject>) {
        *(this as *mut MatcherBase<Handle<HeapObject>>) = <MatcherBase<Handle<HeapObject>>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_HEAP_OBJECT_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<MachineRepresentation>>::new_copy(other as *const MatcherBase<MachineRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_MACHINE_REPRESENTATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<MachineRepresentation>>::destroy_machine_representation(
            this as *mut MatcherBase<MachineRepresentation>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<MachineRepresentation>) {
        <MatcherBase<MachineRepresentation>>::construct_from_m(this as *mut MatcherBase<MachineRepresentation>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_MACHINE_REPRESENTATION_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: MachineRepresentation) {
        *(this as *mut MatcherBase<MachineRepresentation>) = <MatcherBase<MachineRepresentation>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_MACHINE_REPRESENTATION_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<MachineType>>::new_copy(other as *const MatcherBase<MachineType>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_MACHINE_TYPE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<MachineType>>::destroy_machine_type(this as *mut MatcherBase<MachineType>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<MachineType>) {
        <MatcherBase<MachineType>>::construct_from_m(this as *mut MatcherBase<MachineType>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_MACHINE_TYPE_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: MachineType) {
        *(this as *mut MatcherBase<MachineType>) = <MatcherBase<MachineType>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_MACHINE_TYPE_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::new_copy(
                other as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_BASIC_BLOCK_PTR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::new_move(
                other as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_BASIC_BLOCK_PTR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_basic_block_ptr(this: *mut Self) {
        MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::destroy_basic_block_ptr(
            this as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<*mut BasicBlock>) {
        MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::construct_from_m(
            this as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_BASIC_BLOCK_PTR_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: *mut BasicBlock) {
        *(this as *mut MatcherBase<*const *mut BasicBlock, *mut BasicBlock>) =
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_BASIC_BLOCK_PTR_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<ContextAccess>>::new_copy(other as *const MatcherBase<ContextAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CONTEXT_ACCESS_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<ContextAccess>>::destroy_context_access(this as *mut MatcherBase<ContextAccess>);
    }
}

impl Matcher<ElementAccess> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<ElementAccess>>::new_copy(other as *const MatcherBase<ElementAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_ELEMENT_ACCESS_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<ElementAccess>>::destroy_element_access(this as *mut MatcherBase<ElementAccess>);
    }
}

impl Matcher<FieldAccess> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<FieldAccess>>::new_copy(other as *const MatcherBase<FieldAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_FIELD_ACCESS_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<FieldAccess>>::destroy_field_access(this as *mut MatcherBase<FieldAccess>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<FieldAccess>) {
        <MatcherBase<FieldAccess>>::construct_from_m(this as *mut MatcherBase<FieldAccess>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_FIELD_ACCESS_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: FieldAccess) {
        *(this as *mut MatcherBase<FieldAccess>) = <MatcherBase<FieldAccess>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_FIELD_ACCESS_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<IfValueParameters>>::new_copy(other as *const MatcherBase<IfValueParameters>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_IF_VALUE_PARAMETERS_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<IfValueParameters>>::destroy_if_value_parameters(this as *mut MatcherBase<IfValueParameters>);
    }
}

impl Matcher<*mut Node> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*mut Node>>::new_copy(other as *const MatcherBase<*mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_NODE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<*mut Node>>::new_move(other as *mut MatcherBase<*mut Node>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_NODE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<*mut Node>>::destroy_node(this as *mut MatcherBase<*mut Node>);
    }

    /// Constructs a null matcher.  Needed for storing Matcher objects in STL
    /// containers.  A default-constructed matcher is not yet initialized.  You
    /// cannot use it until a valid value has been assigned to it.
    /// NOLINT
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: <MatcherBase<*mut Node>>::new(), _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(MATCHER_NODE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_node(this: *mut Self, impl_: *const MatcherInterface<*const *mut Node>) {
        <MatcherBase<*mut Node>>::construct::<*const *mut Node>(this as *mut MatcherBase<*mut Node>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_from_as(this: *mut Self, impl_: *const MatcherInterface<*mut Node>) {
        <MatcherBase<*mut Node>>::construct::<*mut Node>(this as *mut MatcherBase<*mut Node>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: *mut Node) {
        *(this as *mut MatcherBase<*mut Node>) = <MatcherBase<*mut Node>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_VTABLE);
        {
            let mut t = rt::room!(EqMatcher<*mut Node>);
            rt::temp!(t_2, Self);
            Self::construct_from_m::<
                *mut EqMatcher<*mut Node>,
                EqMatcher<*mut Node>,
                MatcherBaseValuePolicy<*mut Node, EqMatcher<*mut Node>>,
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut Node, *mut Node>::new_copy(
                other as *const MatcherBase<*const *mut Node, *mut Node>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_NODE_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const *mut Node, *mut Node>::new_move(
                other as *mut MatcherBase<*const *mut Node, *mut Node>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_NODE_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) {
        MatcherBase::<*const *mut Node, *mut Node>::destroy_node(this as *mut MatcherBase<*const *mut Node, *mut Node>);
    }

    #[inline]
    pub unsafe fn construct_from_node(this: *mut Self, impl_: *const MatcherInterface<*const *mut Node>) {
        MatcherBase::<*const *mut Node, *mut Node>::construct(
            this as *mut MatcherBase<*const *mut Node, *mut Node>,
            impl_,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_2_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: *mut Node) {
        *(this as *mut MatcherBase<*const *mut Node, *mut Node>) = MatcherBase::<*const *mut Node, *mut Node>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_2_VTABLE);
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
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_2_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<NumberOperationHint>>::new_copy(other as *const MatcherBase<NumberOperationHint>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_NUMBER_OPERATION_HINT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<NumberOperationHint>>::destroy_number_operation_hint(
            this as *mut MatcherBase<NumberOperationHint>,
        );
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<NumberOperationHint>) {
        <MatcherBase<NumberOperationHint>>::construct_from_m(this as *mut MatcherBase<NumberOperationHint>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_NUMBER_OPERATION_HINT_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: NumberOperationHint) {
        *(this as *mut MatcherBase<NumberOperationHint>) = <MatcherBase<NumberOperationHint>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_NUMBER_OPERATION_HINT_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<ObjectAccess>>::new_copy(other as *const MatcherBase<ObjectAccess>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_OBJECT_ACCESS_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<ObjectAccess>>::destroy_object_access(this as *mut MatcherBase<ObjectAccess>);
    }
}

impl Matcher<StackSlotRepresentation> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<StackSlotRepresentation>>::new_copy(
                other as *const MatcherBase<StackSlotRepresentation>,
            ),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_STACK_SLOT_REPRESENTATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<StackSlotRepresentation>>::destroy_stack_slot_representation(
            this as *mut MatcherBase<StackSlotRepresentation>,
        );
    }
}

impl Matcher<StoreRepresentation> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<StoreRepresentation>>::new_copy(other as *const MatcherBase<StoreRepresentation>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_STORE_REPRESENTATION_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<StoreRepresentation>>::destroy_store_representation(this as *mut MatcherBase<StoreRepresentation>);
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<StoreRepresentation>) {
        <MatcherBase<StoreRepresentation>>::construct_from_m(this as *mut MatcherBase<StoreRepresentation>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_STORE_REPRESENTATION_VTABLE);
    }

    pub unsafe fn construct_from_value(this: *mut Self, value: StoreRepresentation) {
        *(this as *mut MatcherBase<StoreRepresentation>) = <MatcherBase<StoreRepresentation>>::new();
        (*this).base.base.vptr = rt::table!(MATCHER_STORE_REPRESENTATION_VTABLE);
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
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Status>>::new_copy(other as *const MatcherBase<Status>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_STATUS_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: <MatcherBase<Status>>::new_move(other as *mut MatcherBase<Status>),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_STATUS_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <MatcherBase<Status>>::destroy_status(this as *mut MatcherBase<Status>); }

    #[inline]
    pub unsafe fn construct_from_as(this: *mut Self, impl_: *const MatcherInterface<Status>) {
        <MatcherBase<Status>>::construct(this as *mut MatcherBase<Status>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_STATUS_2_VTABLE);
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

pub static MATCHER_I8_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const *mut i8, *mut i8>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const *mut i8, *mut i8> {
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
    rt::VTable<MatcherVtable<*const EmbedderStackState, EmbedderStackState>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const EmbedderStackState, EmbedderStackState> {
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

pub static MATCHER_F64_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const f64, f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const f64, f64> {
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

pub static MATCHER_I32_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const i32, i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const i32, i32> {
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

pub static MATCHER_USE_COUNTER_FEATURE_MAP_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<*const MapI32UseCounterFeature, MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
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

pub static MATCHER_USE_COUNTER_FEATURE_PAIR_VTABLE: rt::Const<(rt::VTable<MatcherVtableUseCounterFeature>,)> =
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

impl rt::Destroy for Matcher<*const span<i32>, span<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const span<i32>, span<i32>>) {
        Matcher::<*const span<i32>, span<i32>>::destroy_i32_span_2(this)
    }
}

pub static MATCHER_I32_SPAN_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const span<i32>, span<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const span<i32>, span<i32>> {
            destroy: Matcher::<*const span<i32>, span<i32>>::destroy_i32_span_2,
            delete: |p0| unsafe {
                Matcher::<*const span<i32>, span<i32>>::destroy_i32_span_2(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const span<i32>, span<i32>>::describe_to(
                    p0 as *const MatcherBase<*const span<i32>, span<i32>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const span<i32>, span<i32>>::describe_negation_to(
                    p0 as *const MatcherBase<*const span<i32>, span<i32>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const tuple_0, tuple_0>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const tuple_0, tuple_0> {
            destroy: Matcher::<*const tuple_0, tuple_0>::destroy_tuple,
            delete: |p0| unsafe {
                Matcher::<*const tuple_0, tuple_0>::destroy_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const tuple_0, tuple_0>::describe_to(
                    p0 as *const MatcherBase<*const tuple_0, tuple_0>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const tuple_0, tuple_0>::describe_negation_to(
                    p0 as *const MatcherBase<*const tuple_0, tuple_0>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_GC_CONFIG_TUPLE_VTABLE: rt::Const<
    (rt::VTable<MatcherVtable<*const TupleGCConfig, TupleGCConfig>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const TupleGCConfig, TupleGCConfig> {
        destroy: Matcher::<*const TupleGCConfig, TupleGCConfig>::destroy_gc_config,
        delete: |p0| unsafe {
            Matcher::<*const TupleGCConfig, TupleGCConfig>::destroy_gc_config(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleGCConfig, TupleGCConfig>::describe_to(
                p0 as *const MatcherBase<*const TupleGCConfig, TupleGCConfig>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleGCConfig, TupleGCConfig>::describe_negation_to(
                p0 as *const MatcherBase<*const TupleGCConfig, TupleGCConfig>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_F64_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const TupleF64, TupleF64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const TupleF64, TupleF64> {
            destroy: Matcher::<*const TupleF64, TupleF64>::destroy_f64_tuple,
            delete: |p0| unsafe {
                Matcher::<*const TupleF64, TupleF64>::destroy_f64_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const TupleF64, TupleF64>::describe_to(
                    p0 as *const MatcherBase<*const TupleF64, TupleF64>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const TupleF64, TupleF64>::describe_negation_to(
                    p0 as *const MatcherBase<*const TupleF64, TupleF64>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_TASK_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherVtableTaskTuple>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableTaskTuple {
        destroy: MatcherTaskTuple::destroy_task_tuple,
        delete: |p0| unsafe {
            MatcherTaskTuple::destroy_task_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseTaskTuple::describe_to(p0 as *const MatcherBaseTaskTuple, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseTaskTuple::describe_negation_to(p0 as *const MatcherBaseTaskTuple, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_USIZE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const tuple_1_4, tuple_1_4>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const tuple_1_4, tuple_1_4> {
            destroy: Matcher::<*const tuple_1_4, tuple_1_4>::destroy_usize_tuple,
            delete: |p0| unsafe {
                Matcher::<*const tuple_1_4, tuple_1_4>::destroy_usize_tuple(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const tuple_1_4, tuple_1_4>::describe_to(
                    p0 as *const MatcherBase<*const tuple_1_4, tuple_1_4>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const tuple_1_4, tuple_1_4>::describe_negation_to(
                    p0 as *const MatcherBase<*const tuple_1_4, tuple_1_4>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_ISOLATE_TUPLE_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<*const TupleIsolateU32, TupleIsolateU32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const TupleIsolateU32, TupleIsolateU32> {
        destroy: Matcher::<*const TupleIsolateU32, TupleIsolateU32>::destroy_isolate,
        delete: |p0| unsafe {
            Matcher::<*const TupleIsolateU32, TupleIsolateU32>::destroy_isolate(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::describe_to(
                p0 as *const MatcherBase<*const TupleIsolateU32, TupleIsolateU32>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::describe_negation_to(
                p0 as *const MatcherBase<*const TupleIsolateU32, TupleIsolateU32>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_ISOLATE_TUPLE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableIsolate>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableIsolate {
            destroy: MatcherIsolate::destroy_isolate,
            delete: |p0| unsafe {
                MatcherIsolate::destroy_isolate(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe { MatcherBaseIsolate::describe_to(p0 as *const MatcherBaseIsolate, p1) },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseIsolate::describe_negation_to(p0 as *const MatcherBaseIsolate, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_ISOLATE_TUPLE_3_VTABLE: rt::Const<(rt::VTable<MatcherVtableIsolate_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtableIsolate_2 {
            destroy: MatcherIsolate_2::destroy_isolate,
            delete: |p0| unsafe {
                MatcherIsolate_2::destroy_isolate(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe { MatcherBaseIsolate_2::describe_to(p0 as *const MatcherBaseIsolate_2, p1) },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseIsolate_2::describe_negation_to(p0 as *const MatcherBaseIsolate_2, p1)
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_ISOLATE_TUPLE_4_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> {
        destroy: Matcher::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::destroy_isolate,
        delete: |p0| unsafe {
            Matcher::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::destroy_isolate(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::describe_to(
                p0 as *const MatcherBase<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::describe_negation_to(
                p0 as *const MatcherBase<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_NODE_TUPLE_VTABLE: rt::Const<(rt::VTable<MatcherVtableNode>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableNode {
        destroy: MatcherNode_2::destroy_node_tuple,
        delete: |p0| unsafe {
            MatcherNode_2::destroy_node_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseNode_2::describe_to(p0 as *const MatcherBaseNode_2, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseNode_2::describe_negation_to(p0 as *const MatcherBaseNode_2, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_NODE_TUPLE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtableNode_2>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableNode_2 {
        destroy: MatcherNode_3::destroy_node_tuple,
        delete: |p0| unsafe {
            MatcherNode_3::destroy_node_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseNode_3::describe_to(p0 as *const MatcherBaseNode_3, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseNode_3::describe_negation_to(p0 as *const MatcherBaseNode_3, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

pub static MATCHER_NODE_TUPLE_3_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>> {
        destroy: Matcher::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::destroy_node_tuple,
        delete: |p0| unsafe {
            Matcher::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::destroy_node_tuple(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::describe_to(
                p0 as *const MatcherBase<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::describe_negation_to(
                p0 as *const MatcherBase<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherTask) { MatcherTask::destroy_task(this) }
}

pub static MATCHER_TASK_VTABLE: rt::Const<(rt::VTable<MatcherVtableTask>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableTask {
        destroy: MatcherTask::destroy_task,
        delete: |p0| unsafe {
            MatcherTask::destroy_task(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseTask::describe_to(p0 as *const MatcherBaseTask, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseTask::describe_negation_to(p0 as *const MatcherBaseTask, p1)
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
    rt::VTable<MatcherVtable<*const UnorderedSetString, UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const UnorderedSetString, UnorderedSetString> {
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

impl rt::Destroy for MatcherI32Vector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherI32Vector) { MatcherI32Vector::destroy_i32_vector(this) }
}

pub static MATCHER_I32_VECTOR_3_VTABLE: rt::Const<(rt::VTable<MatcherVtableI32Vector>,)> =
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

impl rt::Destroy for MatcherStringVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherStringVector) { MatcherStringVector::destroy_string_vector(this) }
}

pub static MATCHER_STRING_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtableString>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableString {
        destroy: MatcherStringVector::destroy_string_vector,
        delete: |p0| unsafe {
            MatcherStringVector::destroy_string_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseString::describe_to(p0 as *const MatcherBaseString, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseString::describe_negation_to(p0 as *const MatcherBaseString, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherU8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherU8) { MatcherU8::destroy_u8_vector(this) }
}

pub static MATCHER_U8_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtableU8>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableU8 {
        destroy: MatcherU8::destroy_u8_vector,
        delete: |p0| unsafe {
            MatcherU8::destroy_u8_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseU8::describe_to(p0 as *const MatcherBaseU8, p1) },
        describe_negation_to: |p0, p1| unsafe { MatcherBaseU8::describe_negation_to(p0 as *const MatcherBaseU8, p1) },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherU16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherU16) { MatcherU16::destroy_u16_vector(this) }
}

pub static MATCHER_U16_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtableU16>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableU16 {
        destroy: MatcherU16::destroy_u16_vector,
        delete: |p0| unsafe {
            MatcherU16::destroy_u16_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseU16::describe_to(p0 as *const MatcherBaseU16, p1) },
        describe_negation_to: |p0, p1| unsafe { MatcherBaseU16::describe_negation_to(p0 as *const MatcherBaseU16, p1) },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const u8, u8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const u8, u8>) { Matcher::<*const u8, u8>::destroy_u8(this) }
}

pub static MATCHER_U8_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const u8, u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const u8, u8> {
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

pub static MATCHER_U32_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const u32, u32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const u32, u32> {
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

impl rt::Destroy for Matcher<*const [u32; 4], [u32; 4]> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const [u32; 4], [u32; 4]>) {
        Matcher::<*const [u32; 4], [u32; 4]>::destroy_u32_array(this)
    }
}

pub static MATCHER_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const [u32; 4], [u32; 4]>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const [u32; 4], [u32; 4]> {
            destroy: Matcher::<*const [u32; 4], [u32; 4]>::destroy_u32_array,
            delete: |p0| unsafe {
                Matcher::<*const [u32; 4], [u32; 4]>::destroy_u32_array(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const [u32; 4], [u32; 4]>::describe_to(
                    p0 as *const MatcherBase<*const [u32; 4], [u32; 4]>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const [u32; 4], [u32; 4]>::describe_negation_to(
                    p0 as *const MatcherBase<*const [u32; 4], [u32; 4]>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const usize, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const usize, usize>) { Matcher::<*const usize, usize>::destroy_usize(this) }
}

pub static MATCHER_USIZE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const usize, usize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const usize, usize> {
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

pub static MATCHER_U16_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const u16, u16>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const u16, u16> {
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

impl rt::Destroy for Matcher<*const Local<Value>, Local<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const Local<Value>, Local<Value>>) {
        Matcher::<*const Local<Value>, Local<Value>>::destroy_value(this)
    }
}

pub static MATCHER_VALUE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const Local<Value>, Local<Value>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const Local<Value>, Local<Value>> {
            destroy: Matcher::<*const Local<Value>, Local<Value>>::destroy_value,
            delete: |p0| unsafe {
                Matcher::<*const Local<Value>, Local<Value>>::destroy_value(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const Local<Value>, Local<Value>>::describe_to(
                    p0 as *const MatcherBase<*const Local<Value>, Local<Value>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const Local<Value>, Local<Value>>::describe_negation_to(
                    p0 as *const MatcherBase<*const Local<Value>, Local<Value>>,
                    p1,
                )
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

pub static MATCHER_SOURCE_LOCATION_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<*const SourceLocation, SourceLocation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const SourceLocation, SourceLocation> {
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

impl rt::Destroy for Matcher<*const ConstVector<i32>, ConstVector<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const ConstVector<i32>, ConstVector<i32>>) {
        Matcher::<*const ConstVector<i32>, ConstVector<i32>>::destroy_i32_vector(this)
    }
}

pub static MATCHER_I32_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<*const ConstVector<i32>, ConstVector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const ConstVector<i32>, ConstVector<i32>> {
        destroy: Matcher::<*const ConstVector<i32>, ConstVector<i32>>::destroy_i32_vector,
        delete: |p0| unsafe {
            Matcher::<*const ConstVector<i32>, ConstVector<i32>>::destroy_i32_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::describe_to(
                p0 as *const MatcherBase<*const ConstVector<i32>, ConstVector<i32>>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::describe_negation_to(
                p0 as *const MatcherBase<*const ConstVector<i32>, ConstVector<i32>>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const Vector<i32>, Vector<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const Vector<i32>, Vector<i32>>) {
        Matcher::<*const Vector<i32>, Vector<i32>>::destroy_i32_vector(this)
    }
}

pub static MATCHER_I32_VECTOR_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const Vector<i32>, Vector<i32>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const Vector<i32>, Vector<i32>> {
            destroy: Matcher::<*const Vector<i32>, Vector<i32>>::destroy_i32_vector,
            delete: |p0| unsafe {
                Matcher::<*const Vector<i32>, Vector<i32>>::destroy_i32_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const Vector<i32>, Vector<i32>>::describe_to(
                    p0 as *const MatcherBase<*const Vector<i32>, Vector<i32>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const Vector<i32>, Vector<i32>>::describe_negation_to(
                    p0 as *const MatcherBase<*const Vector<i32>, Vector<i32>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const TNode<Context>, TNode<Context>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const TNode<Context>, TNode<Context>>) {
        Matcher::<*const TNode<Context>, TNode<Context>>::destroy_context(this)
    }
}

pub static MATCHER_CONTEXT_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const TNode<Context>, TNode<Context>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const TNode<Context>, TNode<Context>> {
            destroy: Matcher::<*const TNode<Context>, TNode<Context>>::destroy_context,
            delete: |p0| unsafe {
                Matcher::<*const TNode<Context>, TNode<Context>>::destroy_context(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Context>, TNode<Context>>::describe_to(
                    p0 as *const MatcherBase<*const TNode<Context>, TNode<Context>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Context>, TNode<Context>>::describe_negation_to(
                    p0 as *const MatcherBase<*const TNode<Context>, TNode<Context>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const TNode<Int32T>, TNode<Int32T>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const TNode<Int32T>, TNode<Int32T>>) {
        Matcher::<*const TNode<Int32T>, TNode<Int32T>>::destroy_int32_t(this)
    }
}

pub static MATCHER_INT32_T_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const TNode<Int32T>, TNode<Int32T>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const TNode<Int32T>, TNode<Int32T>> {
            destroy: Matcher::<*const TNode<Int32T>, TNode<Int32T>>::destroy_int32_t,
            delete: |p0| unsafe {
                Matcher::<*const TNode<Int32T>, TNode<Int32T>>::destroy_int32_t(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::describe_to(
                    p0 as *const MatcherBase<*const TNode<Int32T>, TNode<Int32T>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::describe_negation_to(
                    p0 as *const MatcherBase<*const TNode<Int32T>, TNode<Int32T>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const TNode<IntPtrT>, TNode<IntPtrT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const TNode<IntPtrT>, TNode<IntPtrT>>) {
        Matcher::<*const TNode<IntPtrT>, TNode<IntPtrT>>::destroy_int_ptr_t(this)
    }
}

pub static MATCHER_INT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const TNode<IntPtrT>, TNode<IntPtrT>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const TNode<IntPtrT>, TNode<IntPtrT>> {
            destroy: Matcher::<*const TNode<IntPtrT>, TNode<IntPtrT>>::destroy_int_ptr_t,
            delete: |p0| unsafe {
                Matcher::<*const TNode<IntPtrT>, TNode<IntPtrT>>::destroy_int_ptr_t(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::describe_to(
                    p0 as *const MatcherBase<*const TNode<IntPtrT>, TNode<IntPtrT>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::describe_negation_to(
                    p0 as *const MatcherBase<*const TNode<IntPtrT>, TNode<IntPtrT>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const TNode<Object>, TNode<Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const TNode<Object>, TNode<Object>>) {
        Matcher::<*const TNode<Object>, TNode<Object>>::destroy_object(this)
    }
}

pub static MATCHER_OBJECT_T_NODE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const TNode<Object>, TNode<Object>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const TNode<Object>, TNode<Object>> {
            destroy: Matcher::<*const TNode<Object>, TNode<Object>>::destroy_object,
            delete: |p0| unsafe {
                Matcher::<*const TNode<Object>, TNode<Object>>::destroy_object(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Object>, TNode<Object>>::describe_to(
                    p0 as *const MatcherBase<*const TNode<Object>, TNode<Object>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Object>, TNode<Object>>::describe_negation_to(
                    p0 as *const MatcherBase<*const TNode<Object>, TNode<Object>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const TNode<Smi>, TNode<Smi>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const TNode<Smi>, TNode<Smi>>) {
        Matcher::<*const TNode<Smi>, TNode<Smi>>::destroy_smi(this)
    }
}

pub static MATCHER_SMI_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const TNode<Smi>, TNode<Smi>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const TNode<Smi>, TNode<Smi>> {
            destroy: Matcher::<*const TNode<Smi>, TNode<Smi>>::destroy_smi,
            delete: |p0| unsafe {
                Matcher::<*const TNode<Smi>, TNode<Smi>>::destroy_smi(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Smi>, TNode<Smi>>::describe_to(
                    p0 as *const MatcherBase<*const TNode<Smi>, TNode<Smi>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Smi>, TNode<Smi>>::describe_negation_to(
                    p0 as *const MatcherBase<*const TNode<Smi>, TNode<Smi>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const TNode<Uint32T>, TNode<Uint32T>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const TNode<Uint32T>, TNode<Uint32T>>) {
        Matcher::<*const TNode<Uint32T>, TNode<Uint32T>>::destroy_uint32_t(this)
    }
}

pub static MATCHER_UINT32_T_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const TNode<Uint32T>, TNode<Uint32T>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const TNode<Uint32T>, TNode<Uint32T>> {
            destroy: Matcher::<*const TNode<Uint32T>, TNode<Uint32T>>::destroy_uint32_t,
            delete: |p0| unsafe {
                Matcher::<*const TNode<Uint32T>, TNode<Uint32T>>::destroy_uint32_t(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::describe_to(
                    p0 as *const MatcherBase<*const TNode<Uint32T>, TNode<Uint32T>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::describe_negation_to(
                    p0 as *const MatcherBase<*const TNode<Uint32T>, TNode<Uint32T>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<*const TNode<UintPtrT>, TNode<UintPtrT>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const TNode<UintPtrT>, TNode<UintPtrT>>) {
        Matcher::<*const TNode<UintPtrT>, TNode<UintPtrT>>::destroy_uint_ptr_t(this)
    }
}

pub static MATCHER_UINT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const TNode<UintPtrT>, TNode<UintPtrT>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const TNode<UintPtrT>, TNode<UintPtrT>> {
            destroy: Matcher::<*const TNode<UintPtrT>, TNode<UintPtrT>>::destroy_uint_ptr_t,
            delete: |p0| unsafe {
                Matcher::<*const TNode<UintPtrT>, TNode<UintPtrT>>::destroy_uint_ptr_t(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::describe_to(
                    p0 as *const MatcherBase<*const TNode<UintPtrT>, TNode<UintPtrT>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::describe_negation_to(
                    p0 as *const MatcherBase<*const TNode<UintPtrT>, TNode<UintPtrT>>,
                    p1,
                )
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

pub static MATCHER_TRY_ABORT_RESULT_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<*const TryAbortResult, TryAbortResult>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const TryAbortResult, TryAbortResult> {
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

impl rt::Destroy for Matcher<*const BasicBlockVector, BasicBlockVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const BasicBlockVector, BasicBlockVector>) {
        Matcher::<*const BasicBlockVector, BasicBlockVector>::destroy_basic_block_vector(this)
    }
}

pub static MATCHER_BASIC_BLOCK_VECTOR_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<*const BasicBlockVector, BasicBlockVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const BasicBlockVector, BasicBlockVector> {
        destroy: Matcher::<*const BasicBlockVector, BasicBlockVector>::destroy_basic_block_vector,
        delete: |p0| unsafe {
            Matcher::<*const BasicBlockVector, BasicBlockVector>::destroy_basic_block_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const BasicBlockVector, BasicBlockVector>::describe_to(
                p0 as *const MatcherBase<*const BasicBlockVector, BasicBlockVector>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const BasicBlockVector, BasicBlockVector>::describe_negation_to(
                p0 as *const MatcherBase<*const BasicBlockVector, BasicBlockVector>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<*const NodeVector, NodeVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<*const NodeVector, NodeVector>) {
        Matcher::<*const NodeVector, NodeVector>::destroy_node_vector(this)
    }
}

pub static MATCHER_NODE_VECTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const NodeVector, NodeVector>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const NodeVector, NodeVector> {
            destroy: Matcher::<*const NodeVector, NodeVector>::destroy_node_vector,
            delete: |p0| unsafe {
                Matcher::<*const NodeVector, NodeVector>::destroy_node_vector(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const NodeVector, NodeVector>::describe_to(
                    p0 as *const MatcherBase<*const NodeVector, NodeVector>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const NodeVector, NodeVector>::describe_negation_to(
                    p0 as *const MatcherBase<*const NodeVector, NodeVector>,
                    p1,
                )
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

pub static MATCHER_BASIC_BLOCK_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const BasicBlock, BasicBlock>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const BasicBlock, BasicBlock> {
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

pub static MATCHER_CALL_DESCRIPTOR_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const CallDescriptor>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const CallDescriptor, *const CallDescriptor> {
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

pub static MATCHER_NODE_INPUTS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const NodeInputs, NodeInputs>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const NodeInputs, NodeInputs> {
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

pub static MATCHER_NODE_USES_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const NodeUses, NodeUses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const NodeUses, NodeUses> {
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

impl rt::Destroy for MatcherU32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherU32) { MatcherU32::destroy_u32_bit_mask(this) }
}

pub static MATCHER_U32_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherVtableU32>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableU32 {
        destroy: MatcherU32::destroy_u32_bit_mask,
        delete: |p0| unsafe {
            MatcherU32::destroy_u32_bit_mask(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseU32::describe_to(p0 as *const MatcherBaseU32, p1) },
        describe_negation_to: |p0, p1| unsafe { MatcherBaseU32::describe_negation_to(p0 as *const MatcherBaseU32, p1) },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for MatcherUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherUsize) { MatcherUsize::destroy_usize_bit_mask(this) }
}

pub static MATCHER_USIZE_BIT_MASK_VTABLE: rt::Const<(rt::VTable<MatcherVtableUsize>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtableUsize {
        destroy: MatcherUsize::destroy_usize_bit_mask,
        delete: |p0| unsafe {
            MatcherUsize::destroy_usize_bit_mask(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { MatcherBaseUsize::describe_to(p0 as *const MatcherBaseUsize, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseUsize::describe_negation_to(p0 as *const MatcherBaseUsize, p1)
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

pub static MATCHER_STATUS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const Status, Status>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const Status, Status> {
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
    unsafe fn destroy(this: *mut Matcher<EmbedderStackState>) { <Matcher<EmbedderStackState>>::destroy(this) }
}

pub static MATCHER_EMBEDDER_STACK_STATE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<EmbedderStackState>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<EmbedderStackState, EmbedderStackState> {
            destroy: <Matcher<EmbedderStackState>>::destroy,
            delete: |p0| unsafe {
                <Matcher<EmbedderStackState>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<GCConfig>) { <Matcher<GCConfig>>::destroy(this) }
}

pub static MATCHER_GC_CONFIG_VTABLE: rt::Const<(rt::VTable<MatcherVtable<GCConfig>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<GCConfig, GCConfig> {
        destroy: <Matcher<GCConfig>>::destroy,
        delete: |p0| unsafe {
            <Matcher<GCConfig>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<f64>) { <Matcher<f64>>::destroy(this) }
}

pub static MATCHER_F64_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<f64, f64> {
        destroy: <Matcher<f64>>::destroy,
        delete: |p0| unsafe {
            <Matcher<f64>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<f32>) { <Matcher<f32>>::destroy(this) }
}

pub static MATCHER_F32_VTABLE: rt::Const<(rt::VTable<MatcherVtable<f32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<f32, f32> {
        destroy: <Matcher<f32>>::destroy,
        delete: |p0| unsafe {
            <Matcher<f32>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<i32>) { <Matcher<i32>>::destroy(this) }
}

pub static MATCHER_I32_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<i32, i32> {
        destroy: <Matcher<i32>>::destroy,
        delete: |p0| unsafe {
            <Matcher<i32>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<isize>) { <Matcher<isize>>::destroy(this) }
}

pub static MATCHER_ISIZE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<isize, isize> {
        destroy: <Matcher<isize>>::destroy,
        delete: |p0| unsafe {
            <Matcher<isize>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<isize>>::describe_to(p0 as *const MatcherBase<isize>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<isize>>::describe_negation_to(p0 as *const MatcherBase<isize>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>) {
        <Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>>::destroy(this)
    }
}

pub static MATCHER_IDLE_TASK_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<
        unique_ptr<IdleTask, default_delete<IdleTask>>,
        unique_ptr<IdleTask, default_delete<IdleTask>>,
    > {
        destroy: <Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>>::destroy,
        delete: |p0| unsafe {
            <Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            <MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>>::describe_to(
                p0 as *const MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>,
                p1,
            )
        },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>>::describe_negation_to(
                p0 as *const MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>>,
                p1,
            )
        },
        _of: std::marker::PhantomData,
    },
},));

impl rt::Destroy for Matcher<unique_ptr<Task, default_delete<Task>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<unique_ptr<Task, default_delete<Task>>>) {
        <Matcher<unique_ptr<Task, default_delete<Task>>>>::destroy(this)
    }
}

pub static MATCHER_TASK_TASK_VTABLE: rt::Const<(rt::VTable<MatcherVtable<unique_ptr<Task, default_delete<Task>>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>> {
            destroy: <Matcher<unique_ptr<Task, default_delete<Task>>>>::destroy,
            delete: |p0| unsafe {
                <Matcher<unique_ptr<Task, default_delete<Task>>>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::describe_to(
                    p0 as *const MatcherBase<unique_ptr<Task, default_delete<Task>>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::describe_negation_to(
                    p0 as *const MatcherBase<unique_ptr<Task, default_delete<Task>>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<u32>) { <Matcher<u32>>::destroy(this) }
}

pub static MATCHER_U32_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<u32, u32> {
        destroy: <Matcher<u32>>::destroy,
        delete: |p0| unsafe {
            <Matcher<u32>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<usize>) { <Matcher<usize>>::destroy(this) }
}

pub static MATCHER_USIZE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<usize, usize> {
        destroy: <Matcher<usize>>::destroy,
        delete: |p0| unsafe {
            <Matcher<usize>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<*mut Isolate>) { <Matcher<*mut Isolate>>::destroy(this) }
}

pub static MATCHER_ISOLATE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*mut Isolate>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*mut Isolate, *mut Isolate> {
            destroy: <Matcher<*mut Isolate>>::destroy,
            delete: |p0| unsafe {
                <Matcher<*mut Isolate>>::destroy(p0);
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
        <Matcher<Local<v8_object::Object>>>::destroy(this)
    }
}

pub static MATCHER_OBJECT_LOCAL_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Local<v8_object::Object>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<Local<v8_object::Object>, Local<v8_object::Object>> {
            destroy: <Matcher<Local<v8_object::Object>>>::destroy,
            delete: |p0| unsafe {
                <Matcher<Local<v8_object::Object>>>::destroy(p0);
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
        <Matcher<Local<SharedArrayBuffer>>>::destroy(this)
    }
}

pub static MATCHER_SHARED_ARRAY_BUFFER_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Local<SharedArrayBuffer>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>> {
            destroy: <Matcher<Local<SharedArrayBuffer>>>::destroy,
            delete: |p0| unsafe {
                <Matcher<Local<SharedArrayBuffer>>>::destroy(p0);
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

impl rt::Destroy for Matcher<FunctionRef<unsafe fn(usize) -> bool>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<FunctionRef<unsafe fn(usize) -> bool>>) {
        <Matcher<FunctionRef<unsafe fn(usize) -> bool>>>::destroy(this)
    }
}

pub static MATCHER_FN_VTABLE: rt::Const<(rt::VTable<MatcherVtable<FunctionRef<unsafe fn(usize) -> bool>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<FunctionRef<unsafe fn(usize) -> bool>, FunctionRef<unsafe fn(usize) -> bool>> {
            destroy: <Matcher<FunctionRef<unsafe fn(usize) -> bool>>>::destroy,
            delete: |p0| unsafe {
                <Matcher<FunctionRef<unsafe fn(usize) -> bool>>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                <MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>>::describe_to(
                    p0 as *const MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>>::describe_negation_to(
                    p0 as *const MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>,
                    p1,
                )
            },
            _of: std::marker::PhantomData,
        },
    },));

impl rt::Destroy for Matcher<ExternalReference> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<ExternalReference>) { <Matcher<ExternalReference>>::destroy(this) }
}

pub static MATCHER_EXTERNAL_REFERENCE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<ExternalReference>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<ExternalReference, ExternalReference> {
            destroy: <Matcher<ExternalReference>>::destroy,
            delete: |p0| unsafe {
                <Matcher<ExternalReference>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<Handle<HeapObject>>) { <Matcher<Handle<HeapObject>>>::destroy(this) }
}

pub static MATCHER_HEAP_OBJECT_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Handle<HeapObject>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<Handle<HeapObject>, Handle<HeapObject>> {
            destroy: <Matcher<Handle<HeapObject>>>::destroy,
            delete: |p0| unsafe {
                <Matcher<Handle<HeapObject>>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<MachineRepresentation>) { <Matcher<MachineRepresentation>>::destroy(this) }
}

pub static MATCHER_MACHINE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherVtable<MachineRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<MachineRepresentation, MachineRepresentation> {
            destroy: <Matcher<MachineRepresentation>>::destroy,
            delete: |p0| unsafe {
                <Matcher<MachineRepresentation>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<MachineType>) { <Matcher<MachineType>>::destroy(this) }
}

pub static MATCHER_MACHINE_TYPE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<MachineType>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<MachineType, MachineType> {
            destroy: <Matcher<MachineType>>::destroy,
            delete: |p0| unsafe {
                <Matcher<MachineType>>::destroy(p0);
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

pub static MATCHER_BASIC_BLOCK_PTR_VTABLE: rt::Const<(
    rt::VTable<MatcherVtable<*const *mut BasicBlock, *mut BasicBlock>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*const *mut BasicBlock, *mut BasicBlock> {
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

pub static MATCHER_CONTEXT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<ContextAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<ContextAccess, ContextAccess> {
            destroy: <Matcher<ContextAccess>>::destroy,
            delete: |p0| unsafe {
                <Matcher<ContextAccess>>::destroy(p0);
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

pub static MATCHER_ELEMENT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<ElementAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<ElementAccess, ElementAccess> {
            destroy: <Matcher<ElementAccess>>::destroy,
            delete: |p0| unsafe {
                <Matcher<ElementAccess>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<FieldAccess>) { <Matcher<FieldAccess>>::destroy(this) }
}

pub static MATCHER_FIELD_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<FieldAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<FieldAccess, FieldAccess> {
            destroy: <Matcher<FieldAccess>>::destroy,
            delete: |p0| unsafe {
                <Matcher<FieldAccess>>::destroy(p0);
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

pub static MATCHER_IF_VALUE_PARAMETERS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<IfValueParameters>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<IfValueParameters, IfValueParameters> {
            destroy: <Matcher<IfValueParameters>>::destroy,
            delete: |p0| unsafe {
                <Matcher<IfValueParameters>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<*mut Node>) { <Matcher<*mut Node>>::destroy(this) }
}

pub static MATCHER_NODE_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*mut Node>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<*mut Node, *mut Node> {
        destroy: <Matcher<*mut Node>>::destroy,
        delete: |p0| unsafe {
            <Matcher<*mut Node>>::destroy(p0);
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
        Matcher::<*const *mut Node, *mut Node>::destroy_node(this)
    }
}

pub static MATCHER_NODE_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<*const *mut Node, *mut Node>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<*const *mut Node, *mut Node> {
            destroy: Matcher::<*const *mut Node, *mut Node>::destroy_node,
            delete: |p0| unsafe {
                Matcher::<*const *mut Node, *mut Node>::destroy_node(p0);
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
    unsafe fn destroy(this: *mut Matcher<NumberOperationHint>) { <Matcher<NumberOperationHint>>::destroy(this) }
}

pub static MATCHER_NUMBER_OPERATION_HINT_VTABLE: rt::Const<(rt::VTable<MatcherVtable<NumberOperationHint>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<NumberOperationHint, NumberOperationHint> {
            destroy: <Matcher<NumberOperationHint>>::destroy,
            delete: |p0| unsafe {
                <Matcher<NumberOperationHint>>::destroy(p0);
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

pub static MATCHER_OBJECT_ACCESS_VTABLE: rt::Const<(rt::VTable<MatcherVtable<ObjectAccess>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<ObjectAccess, ObjectAccess> {
            destroy: <Matcher<ObjectAccess>>::destroy,
            delete: |p0| unsafe {
                <Matcher<ObjectAccess>>::destroy(p0);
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

pub static MATCHER_STACK_SLOT_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherVtable<StackSlotRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<StackSlotRepresentation, StackSlotRepresentation> {
            destroy: <Matcher<StackSlotRepresentation>>::destroy,
            delete: |p0| unsafe {
                <Matcher<StackSlotRepresentation>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<StoreRepresentation>) { <Matcher<StoreRepresentation>>::destroy(this) }
}

pub static MATCHER_STORE_REPRESENTATION_VTABLE: rt::Const<(rt::VTable<MatcherVtable<StoreRepresentation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherVtable::<StoreRepresentation, StoreRepresentation> {
            destroy: <Matcher<StoreRepresentation>>::destroy,
            delete: |p0| unsafe {
                <Matcher<StoreRepresentation>>::destroy(p0);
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
    unsafe fn destroy(this: *mut Matcher<Status>) { <Matcher<Status>>::destroy(this) }
}

pub static MATCHER_STATUS_2_VTABLE: rt::Const<(rt::VTable<MatcherVtable<Status>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherVtable::<Status, Status> {
        destroy: <Matcher<Status>>::destroy,
        delete: |p0| unsafe {
            <Matcher<Status>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe { <MatcherBase<Status>>::describe_to(p0 as *const MatcherBase<Status>, p1) },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<Status>>::describe_negation_to(p0 as *const MatcherBase<Status>, p1)
        },
        _of: std::marker::PhantomData,
    },
},));

impl PolymorphicMatcherMonomorphicImpl<EndsWithMatcher, *const string> {
    #[inline]
    pub unsafe fn new(impl_: *const EndsWithMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const string>::new_string(),
            impl_: EndsWithMatcher::new_copy(impl_),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_ENDS_WITH_MATCHER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        EndsWithMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        EndsWithMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const string, listener: *mut MatchResultListener) -> bool {
        EndsWithMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_ENDS_WITH_MATCHER_VTABLE);
        EndsWithMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterface::<*const string>::destroy_string(this as *mut MatcherInterface<*const string>);
    }
}

impl PolymorphicMatcherMonomorphicImpl<FieldMatcher, *const GCConfig> {
    #[inline]
    pub unsafe fn new(impl_: *const FieldMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const GCConfig>::new_gc_config(),
            impl_: FieldMatcher::new_copy(impl_),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_GC_CONFIG_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        FieldMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        FieldMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const GCConfig, listener: *mut MatchResultListener) -> bool {
        FieldMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_GC_CONFIG_VTABLE);
        FieldMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterface::<*const GCConfig>::destroy_gc_config(this as *mut MatcherInterface<*const GCConfig>);
    }
}

impl PolymorphicMatcherMonomorphicImpl<HasSubstrMatcher, *const string> {
    #[inline]
    pub unsafe fn new(impl_: *const HasSubstrMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const string>::new_string(),
            impl_: HasSubstrMatcher::new_copy(impl_),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_HAS_SUBSTR_MATCHER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        HasSubstrMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        HasSubstrMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const string, listener: *mut MatchResultListener) -> bool {
        HasSubstrMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_HAS_SUBSTR_MATCHER_VTABLE);
        HasSubstrMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterface::<*const string>::destroy_string(this as *mut MatcherInterface<*const string>);
    }
}

impl PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, *const UnorderedSetString> {
    #[inline]
    pub unsafe fn new(impl_: IsEmptyMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const UnorderedSetString>::new_string_unordered_set(),
            impl_,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_EMPTY_MATCHER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) { (*this).impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) { (*this).impl_.describe_negation_to(os); }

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
        MatcherInterface::<*const UnorderedSetString>::destroy_string_unordered_set(
            this as *mut MatcherInterface<*const UnorderedSetString>,
        );
    }
}

impl PolymorphicMatcherMonomorphicImplTask {
    #[inline]
    pub unsafe fn new(impl_: IsNullMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const unique_ptr<Task, default_delete<Task>>>::new_task(),
            impl_,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_NULL_MATCHER_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) { (*this).impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) { (*this).impl_.describe_negation_to(os); }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const unique_ptr<Task, default_delete<Task>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        (*this).impl_.match_and_explain_task(*x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const unique_ptr<Task, default_delete<Task>>>::destroy_task(
            this as *mut MatcherInterface<*const unique_ptr<Task, default_delete<Task>>>,
        );
    }
}

impl PolymorphicMatcherMonomorphicImpl<IsNullMatcher, *const *mut Node> {
    #[inline]
    pub unsafe fn new(impl_: IsNullMatcher) -> Self {
        let mut this =
            Self { base: MatcherInterface::<*const *mut Node>::new_node(), impl_, _of: std::marker::PhantomData };
        this.base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_NULL_MATCHER_NODE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) { (*this).impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) { (*this).impl_.describe_negation_to(os); }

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
        MatcherInterface::<*const *mut Node>::destroy_node(this as *mut MatcherInterface<*const *mut Node>);
    }
}

impl PolymorphicMatcherMonomorphicImpl<MatchesRegexMatcher, *const string> {
    #[inline]
    pub unsafe fn new(impl_: *const MatchesRegexMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const string>::new_string(),
            impl_: MatchesRegexMatcher::new_copy(impl_),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_MATCHES_REGEX_MATCHER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        MatchesRegexMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        MatchesRegexMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const string, listener: *mut MatchResultListener) -> bool {
        MatchesRegexMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_MATCHES_REGEX_MATCHER_VTABLE);
        MatchesRegexMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterface::<*const string>::destroy_string(this as *mut MatcherInterface<*const string>);
    }
}

impl PolymorphicMatcherMonomorphicImpl<StartsWithMatcher, *const string> {
    #[inline]
    pub unsafe fn new(impl_: *const StartsWithMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const string>::new_string(),
            impl_: StartsWithMatcher::new_copy(impl_),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STARTS_WITH_MATCHER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        StartsWithMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        StartsWithMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const string, listener: *mut MatchResultListener) -> bool {
        StartsWithMatcher::match_and_explain(&raw const (*this).impl_, x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STARTS_WITH_MATCHER_VTABLE);
        StartsWithMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterface::<*const string>::destroy_string(this as *mut MatcherInterface<*const string>);
    }
}

impl PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, *const *mut i8> {
    #[inline]
    pub unsafe fn new(impl_: *const StrEqualityMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const *mut i8>::new_i8(),
            impl_: StrEqualityMatcher::new_copy(impl_),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STR_EQUALITY_MATCHER_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        StrEqualityMatcher::describe_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        StrEqualityMatcher::describe_negation_to(&raw const (*this).impl_, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const *mut i8, listener: *mut MatchResultListener) -> bool {
        StrEqualityMatcher::match_and_explain(&raw const (*this).impl_, *x, listener)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STR_EQUALITY_MATCHER_VTABLE);
        StrEqualityMatcher::destroy(&raw mut (*this).impl_);
        MatcherInterface::<*const *mut i8>::destroy_i8(this as *mut MatcherInterface<*const *mut i8>);
    }
}

impl PolymorphicMatcher<FieldMatcher> {
    #[inline]
    pub unsafe fn to_gc_config_matcher(ret: *mut Matcher<GCConfig>, this: *const Self) {
        <Matcher<GCConfig>>::construct_from_gc_config(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImpl<FieldMatcher, *const GCConfig>>())
                    as *mut PolymorphicMatcherMonomorphicImpl<FieldMatcher, *const GCConfig>,
                PolymorphicMatcherMonomorphicImpl::<FieldMatcher, *const GCConfig>::new(&raw const (*this).impl_),
            ) as *const MatcherInterface<*const GCConfig>,
        );
    }
}

impl PolymorphicMatcher<IsEmptyMatcher> {
    #[inline]
    pub unsafe fn to_string_unordered_set_matcher(
        ret: *mut Matcher<*const UnorderedSetString, UnorderedSetString>,
        this: *const Self,
    ) {
        Matcher::<*const UnorderedSetString, UnorderedSetString>::construct_from_string_unordered_set(
            ret,
            rt::new_at(
                rt::operator_new(
                    size_of::<PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, *const UnorderedSetString>>(),
                ) as *mut PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, *const UnorderedSetString>,
                PolymorphicMatcherMonomorphicImpl::<IsEmptyMatcher, *const UnorderedSetString>::new((*this).impl_),
            ) as *const MatcherInterface<*const UnorderedSetString>,
        );
    }
}

impl PolymorphicMatcher<IsNullMatcher> {
    #[inline]
    pub unsafe fn to_task_unique_ptr_matcher(ret: *mut MatcherTask, this: *const Self) {
        MatcherTask::construct_from_task(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImplTask>())
                    as *mut PolymorphicMatcherMonomorphicImplTask,
                PolymorphicMatcherMonomorphicImplTask::new((*this).impl_),
            ) as *const MatcherInterface<*const unique_ptr<Task, default_delete<Task>>>,
        );
    }

    #[inline]
    pub unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self) {
        Matcher::<*const *mut Node, *mut Node>::construct_from_node(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImpl<IsNullMatcher, *const *mut Node>>())
                    as *mut PolymorphicMatcherMonomorphicImpl<IsNullMatcher, *const *mut Node>,
                PolymorphicMatcherMonomorphicImpl::<IsNullMatcher, *const *mut Node>::new((*this).impl_),
            ) as *const MatcherInterface<*const *mut Node>,
        );
    }
}

impl PolymorphicMatcher<StrEqualityMatcher> {
    #[inline]
    pub unsafe fn to_i8_ptr_matcher(ret: *mut Matcher<*const *mut i8, *mut i8>, this: *const Self) {
        Matcher::<*const *mut i8, *mut i8>::construct_from_i8(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, *const *mut i8>>())
                    as *mut PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, *const *mut i8>,
                PolymorphicMatcherMonomorphicImpl::<StrEqualityMatcher, *const *mut i8>::new(&raw const (*this).impl_),
            ) as *const MatcherInterface<*const *mut i8>,
        );
    }
}

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_ENDS_WITH_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<EndsWithMatcher, *const string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<EndsWithMatcher, *const string> {
        destroy: PolymorphicMatcherMonomorphicImpl::<EndsWithMatcher, *const string>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImpl::<EndsWithMatcher, *const string>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImpl::<EndsWithMatcher, *const string>::describe_to,
        describe_negation_to: PolymorphicMatcherMonomorphicImpl::<EndsWithMatcher, *const string>::describe_negation_to,
        match_and_explain: PolymorphicMatcherMonomorphicImpl::<EndsWithMatcher, *const string>::match_and_explain,
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_GC_CONFIG_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<FieldMatcher, *const GCConfig>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<FieldMatcher, *const GCConfig> {
        destroy: PolymorphicMatcherMonomorphicImpl::<FieldMatcher, *const GCConfig>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImpl::<FieldMatcher, *const GCConfig>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImpl::<FieldMatcher, *const GCConfig>::describe_to,
        describe_negation_to: PolymorphicMatcherMonomorphicImpl::<FieldMatcher, *const GCConfig>::describe_negation_to,
        match_and_explain: PolymorphicMatcherMonomorphicImpl::<FieldMatcher, *const GCConfig>::match_and_explain,
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_HAS_SUBSTR_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<HasSubstrMatcher, *const string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<HasSubstrMatcher, *const string> {
        destroy: PolymorphicMatcherMonomorphicImpl::<HasSubstrMatcher, *const string>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImpl::<HasSubstrMatcher, *const string>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImpl::<HasSubstrMatcher, *const string>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImpl::<HasSubstrMatcher, *const string>::describe_negation_to,
        match_and_explain: PolymorphicMatcherMonomorphicImpl::<HasSubstrMatcher, *const string>::match_and_explain,
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_EMPTY_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<IsEmptyMatcher, *const UnorderedSetString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<IsEmptyMatcher, *const UnorderedSetString> {
        destroy: PolymorphicMatcherMonomorphicImpl::<IsEmptyMatcher, *const UnorderedSetString>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImpl::<IsEmptyMatcher, *const UnorderedSetString>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImpl::<IsEmptyMatcher, *const UnorderedSetString>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImpl::<IsEmptyMatcher, *const UnorderedSetString>::describe_negation_to,
        match_and_explain:
            PolymorphicMatcherMonomorphicImpl::<IsEmptyMatcher, *const UnorderedSetString>::match_and_explain,
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_NULL_MATCHER_TASK_VTABLE: rt::Const<(
    rt::VTable<MonomorphicImplVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MonomorphicImplVtable {
        destroy: PolymorphicMatcherMonomorphicImplTask::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImplTask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImplTask::describe_to,
        describe_negation_to: PolymorphicMatcherMonomorphicImplTask::describe_negation_to,
        match_and_explain: PolymorphicMatcherMonomorphicImplTask::match_and_explain,
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_IS_NULL_MATCHER_NODE_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const *mut Node>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<IsNullMatcher, *const *mut Node> {
        destroy: PolymorphicMatcherMonomorphicImpl::<IsNullMatcher, *const *mut Node>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImpl::<IsNullMatcher, *const *mut Node>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImpl::<IsNullMatcher, *const *mut Node>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImpl::<IsNullMatcher, *const *mut Node>::describe_negation_to,
        match_and_explain: PolymorphicMatcherMonomorphicImpl::<IsNullMatcher, *const *mut Node>::match_and_explain,
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_MATCHES_REGEX_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<MatchesRegexMatcher, *const string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<MatchesRegexMatcher, *const string> {
        destroy: PolymorphicMatcherMonomorphicImpl::<MatchesRegexMatcher, *const string>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImpl::<MatchesRegexMatcher, *const string>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImpl::<MatchesRegexMatcher, *const string>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImpl::<MatchesRegexMatcher, *const string>::describe_negation_to,
        match_and_explain: PolymorphicMatcherMonomorphicImpl::<MatchesRegexMatcher, *const string>::match_and_explain,
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STARTS_WITH_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<StartsWithMatcher, *const string>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<StartsWithMatcher, *const string> {
        destroy: PolymorphicMatcherMonomorphicImpl::<StartsWithMatcher, *const string>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImpl::<StartsWithMatcher, *const string>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImpl::<StartsWithMatcher, *const string>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImpl::<StartsWithMatcher, *const string>::describe_negation_to,
        match_and_explain: PolymorphicMatcherMonomorphicImpl::<StartsWithMatcher, *const string>::match_and_explain,
    },
},));

pub static POLYMORPHIC_MATCHER_MONOMORPHIC_IMPL_STRING_STR_EQUALITY_MATCHER_VTABLE: rt::Const<(
    rt::VTable<PolymorphicMatcherMonomorphicImplVtable<StrEqualityMatcher, *const *mut i8>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: PolymorphicMatcherMonomorphicImplVtable::<StrEqualityMatcher, *const *mut i8> {
        destroy: PolymorphicMatcherMonomorphicImpl::<StrEqualityMatcher, *const *mut i8>::destroy,
        delete: |p0| unsafe {
            PolymorphicMatcherMonomorphicImpl::<StrEqualityMatcher, *const *mut i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: PolymorphicMatcherMonomorphicImpl::<StrEqualityMatcher, *const *mut i8>::describe_to,
        describe_negation_to:
            PolymorphicMatcherMonomorphicImpl::<StrEqualityMatcher, *const *mut i8>::describe_negation_to,
        match_and_explain: PolymorphicMatcherMonomorphicImpl::<StrEqualityMatcher, *const *mut i8>::match_and_explain,
    },
},));

/// Creates a matcher from its implementation.
/// DEPRECATED: Especially in the generic code, prefer:
///   Matcher<T>(new MyMatcherImpl<const T&>(...));
///
/// make_matcher may create a Matcher that accepts its argument by value, which
/// leads to unnecessary copies & lack of support for non-copyable types.
#[inline]
pub unsafe fn make_matcher(ret: *mut Matcher<*const f64, f64>, impl_: *const MatcherInterface<*const f64>) {
    Matcher::<*const f64, f64>::construct_from_f64(ret, impl_);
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
    PolymorphicMatcher::<MatchesRegexMatcher>::new(impl_)
}

impl ComparisonBase<string> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self { Self { rhs: string::new_copy(&raw const (*other).rhs) } }
}

impl ComparisonBase<*mut rt::c_void> {
    #[inline]
    pub unsafe fn from_mutrtcvoid(rhs: *const *mut rt::c_void) -> Self {
        Self { rhs: std::ptr::null_mut::<rt::c_void>() }
    }

    #[inline]
    pub unsafe fn match_and_explain_mutrtcvoid(this: *const Self, lhs: *mut Node, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_mutrtcvoid(lhs, &raw const (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_mutrtcvoid(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<*mut rt::c_void>::desc()), c" ".as_ptr());
        universal_print_mutrtcvoid(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_mutrtcvoid(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<*mut rt::c_void>::negated_desc()), c" ".as_ptr());
        universal_print_mutrtcvoid(&raw const (*this).rhs, os);
    }
}

impl ComparisonBase<FieldAccess> {
    #[inline]
    pub unsafe fn from_field_access(rhs: *const FieldAccess) -> Self { Self { rhs: *rhs } }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: *const FieldAccess, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_field_access(lhs, &raw const (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_field_access(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<FieldAccess>::desc()), c" ".as_ptr());
        universal_print_2::<*const FieldAccess, UniversalPrinter>(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_field_access(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<FieldAccess>::negated_desc()), c" ".as_ptr());
        universal_print_2::<*const FieldAccess, UniversalPrinter>(&raw const (*this).rhs, os);
    }
}

impl ComparisonBase<*const i8> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: *const string, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call::<i8>(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_str(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<*const i8>::desc()), c" ".as_ptr());
        universal_print_str((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_str(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<*const i8>::negated_desc()), c" ".as_ptr());
        universal_print_str((*this).rhs, os);
    }
}

impl ComparisonBase<EmbedderStackState> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: EmbedderStackState, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_embedder_stack_state(lhs, (*this).rhs)
    }
}

impl ComparisonBase<f64> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: f64, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_f64(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_f64(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<f64>::desc()), c" ".as_ptr());
        universal_print_f64((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_f64(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<f64>::negated_desc()), c" ".as_ptr());
        universal_print_f64((*this).rhs, os);
    }
}

impl ComparisonBase<f32> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: f32, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_f32(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_f32(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<f32>::desc()), c" ".as_ptr());
        universal_print_f32((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_f32(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<f32>::negated_desc()), c" ".as_ptr());
        universal_print_f32((*this).rhs, os);
    }
}

impl ComparisonBase<i32> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: i32, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_i32(lhs, (*this).rhs)
    }
}

impl ComparisonBase<isize> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: isize, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_isize(lhs, (*this).rhs)
    }
}

impl ComparisonBase<pair<UseCounterFeature, i32>> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: pair<UseCounterFeature, i32>, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_use_counter_feature(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_use_counter_feature(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<pair<UseCounterFeature, i32>>::desc()), c" ".as_ptr());
        universal_print_3::<pair<UseCounterFeature, i32>, UseCounterFeature, i32>(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_use_counter_feature(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<pair<UseCounterFeature, i32>>::negated_desc()), c" ".as_ptr());
        universal_print_3::<pair<UseCounterFeature, i32>, UseCounterFeature, i32>(&raw const (*this).rhs, os);
    }
}

impl ComparisonBase<u8> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: u8, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_u8(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_u8(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<u8>::desc()), c" ".as_ptr());
        universal_print_u8((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_u8(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<u8>::negated_desc()), c" ".as_ptr());
        universal_print_u8((*this).rhs, os);
    }
}

impl ComparisonBase<u32> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: u32, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_u32_u32(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn match_and_explain_u32(this: *const Self, lhs: usize, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_u32_usize(lhs, (*this).rhs)
    }
}

impl ComparisonBase<usize> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: usize, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_usize(lhs, (*this).rhs)
    }
}

impl ComparisonBase<u16> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: u16, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_u16(lhs, (*this).rhs)
    }
}

impl ComparisonBase<Local<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: *const Local<SharedArrayBuffer>, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_shared_array_buffer(lhs, &raw const (*this).rhs)
    }
}

impl ComparisonBase<ExternalReference> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: ExternalReference, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_external_reference(lhs, (*this).rhs)
    }
}

impl ComparisonBase<Handle<HeapObject>> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: Handle<HeapObject>, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_heap_object(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_heap_object(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<Handle<HeapObject>>::desc()), c" ".as_ptr());
        universal_print_5::<Handle<HeapObject>, HeapObject>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_heap_object(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<Handle<HeapObject>>::negated_desc()), c" ".as_ptr());
        universal_print_5::<Handle<HeapObject>, HeapObject>((*this).rhs, os);
    }
}

impl ComparisonBase<MachineRepresentation> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: MachineRepresentation, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_machine_representation(lhs, (*this).rhs)
    }
}

impl ComparisonBase<MachineType> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: MachineType, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_machine_type(lhs, (*this).rhs)
    }
}

impl ComparisonBase<TryAbortResult> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: TryAbortResult, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_try_abort_result(lhs, (*this).rhs)
    }
}

impl ComparisonBase<NumberOperationHint> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: NumberOperationHint, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_number_operation_hint(lhs, (*this).rhs)
    }
}

impl ComparisonBase<StoreRepresentation> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: StoreRepresentation, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_store_representation(lhs, (*this).rhs)
    }
}

impl EqMatcher<string> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { base: ComparisonBase::<string>::new_copy(other as *const ComparisonBase<string>) }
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
    pub unsafe fn match_and_explain(this: *const Self, s: *const string, p2: *mut MatchResultListener) -> bool {
        rt::scoped!(string, s2 = string::new_copy(s));
        if (*this).full_match {
            RE::full_match(&raw const s2, (*this).regex.deref())
        } else {
            RE::partial_match(&raw const s2, (*this).regex.deref())
        }
    }
}

pub unsafe fn contains_regex_str(regex: *const i8) -> PolymorphicMatcher<MatchesRegexMatcher> {
    rt::temp!(t, string);
    let p = rt::operator_new(size_of::<RE>()) as *mut RE;
    *t.p() = string::with_s(regex, rt::zeroed!(allocator<i8>));
    RE::construct(p, t.live());
    contains_regex(p)
}

pub unsafe fn contains_regex_string(regex: *const string) -> PolymorphicMatcher<MatchesRegexMatcher> {
    rt::temp!(t, string);
    let p = rt::operator_new(size_of::<RE>()) as *mut RE;
    *t.p() = string::new_copy(regex);
    RE::construct(p, t.live());
    contains_regex(p)
}
