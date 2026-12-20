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

use crate::include::v8_maybe;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_object::Object;
use crate::include::v8_platform::{IdleTask, Task};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, atomic};
use crate::lib::functional::EqualToVoid;
use crate::lib::memory::{
    Delete, UniquePtrDefaultDelete, allocator, default_delete, shared_ptr, shared_ptr_shared_ptr_default_delete,
    unique_ptr,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::{make_tuple_2, tuple, tuple_0, tuple_1_2, tuple_1_4, tuple_2, tuple_2_2, tuple_4};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::logging::Shl;
use crate::src::base::string_format::PrintArrayType;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT, Word32T};
use crate::src::compiler::common_operator::IfValueParameters;
use crate::src::compiler::js_operator::ContextAccess;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{StackSlotRepresentation, StoreRepresentation};
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
use crate::src::compiler::operator::PrintOpcode;
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, NumberOperationHint, ObjectAccess};
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::objects;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::BitMask;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::universal_print_string;
use crate::test_::unittests::compiler::node_test_utils;
use crate::third_party::googletest::src::googlemock::include::gmock::{gmock_matchers, gmock_spec_builders};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, ConstructStr, ConstructWithValue, IsNullMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintTo, UniversalPrinter, universal_print, universal_print_2, universal_print_4, universal_print_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, RE,
};
use crate::third_party::googletest::src::googletest::src::gtest::is_true;
use crate::third_party::inspector_protocol::crdtp::status::Status;
#[cfg(feature = "unittests")]
use crate::lib::map::MapI32UseCounterFeature;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{TupleIsolateLocal, TupleTask, TupleUniquePtr};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, FieldMatcher, HasSubstrMatcher, StartsWithMatcher, StrEqualityMatcher,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MATCHER_BASE_F64_2_VTABLE, MATCHER_BASE_ISOLATE_VTABLE, MATCHER_BASE_NODE_2_VTABLE, MATCHER_BASE_NODE_VTABLE,
    MATCHER_ISOLATE_VTABLE, MATCHER_NODE_2_VTABLE, MATCHER_NODE_VTABLE, V_TABLE_ANYTHING_MATCHER_GC_CONFIG,
    V_TABLE_ANYTHING_MATCHER_ISOLATE, V_TABLE_ANYTHING_MATCHER_NODE, V_TABLE_CONTEXT_EQ_MATCHER,
    V_TABLE_F32_EQ_MATCHER, V_TABLE_F32_MATCHER_INTERFACE, V_TABLE_F64_EQ_MATCHER, V_TABLE_F64_EQ_MATCHER_2,
    V_TABLE_F64_MATCHER_INTERFACE, V_TABLE_F64_MATCHER_INTERFACE_2, V_TABLE_F64_MATCHER_INTERFACE_3, V_TABLE_GC_CONFIG,
    V_TABLE_HEAP_OBJECT_T_NODE, V_TABLE_I32_EQ_MATCHER_2, V_TABLE_I32_MATCHER_INTERFACE, V_TABLE_INT_PTR_T_EQ_MATCHER,
    V_TABLE_ISOLATE, V_TABLE_MUTRTCVOID, V_TABLE_NODE_EQ_MATCHER, V_TABLE_NODE_EQ_MATCHER_2,
    V_TABLE_NODE_MATCHER_INTERFACE, V_TABLE_NODE_MATCHER_INTERFACE_2, V_TABLE_NODE_MATCHER_INTERFACE_3,
    V_TABLE_OBJECT_EQ_MATCHER, V_TABLE_STR, V_TABLE_STRING_MATCHER_INTERFACE, V_TABLE_TRY_ABORT_RESULT_EQ_MATCHER,
    V_TABLE_TRY_ABORT_RESULT_MATCHER_INTERFACE, V_TABLE_UINT32_T_EQ_MATCHER, V_TABLE_WORD32_T,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ConstructWithImplF64, ToNodePtrMatcher,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;

// To implement a matcher Foo for type T, define:
//   1. a class FooMatcherMatcher that implements the matcher interface:
//     using is_gtest_matcher = void;
//     bool MatchAndExplain(const T&, std::ostream*) const;
//       (MatchResultListener* can also be used instead of std::ostream*)
//     void DescribeTo(std::ostream*) const;
//     void DescribeNegationTo(std::ostream*) const;
//
//   2. a factory function that creates a Matcher<T> object from a
//      FooMatcherMatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchResultListener {
    pub vptr: *const rt::Table,
    pub stream: *mut ostream,
}

impl MatchResultListener {
    /// Creates a listener object with the given underlying ostream.  The
    /// listener does not own the ostream, and does not dereference it
    /// in the constructor or destructor.
    #[inline]
    pub unsafe fn new(os: *mut ostream) -> Self { Self { vptr: rt::table!(MATCH_RESULT_LISTENER_VTABLE), stream: os } }

    /// Streams x to the underlying ostream; does nothing if the ostream
    /// is NULL.
    #[inline]
    pub unsafe fn shl_i8<const N: usize>(this: *mut Self, x: *const [i8; N]) -> *mut Self {
        if !(*this).stream.is_null() {
            print_str((*this).stream, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_3<T: Copy, U: Copy>(this: *mut Self, x: *const T) -> *mut Self
    where
        *mut ostream: PrintArrayType<T, U>,
    {
        if !(*this).stream.is_null() {
            <*mut ostream as PrintArrayType<T, U>>::print_array_type((*this).stream, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn shl<T: Copy>(this: *mut Self, x: *const T) -> *mut Self
    where
        ostream: Shl<T>,
    {
        if !(*this).stream.is_null() {
            <ostream as Shl<T>>::shl((*this).stream, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy>(this: *mut Self, x: *const T) -> *mut Self
    where
        *mut ostream: PrintOpcode<*const T>,
    {
        if !(*this).stream.is_null() {
            <*mut ostream as PrintOpcode<*const T>>::print_opcode((*this).stream, x);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_4<T: Copy>(this: *mut Self, x: *const T) -> *mut Self
    where
        *mut ostream: PrintOpcode<T>,
    {
        if !(*this).stream.is_null() {
            <*mut ostream as PrintOpcode<T>>::print_opcode((*this).stream, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_string(this: *mut Self, x: *const string) -> *mut Self {
        if !(*this).stream.is_null() {
            print_string((*this).stream, x);
        }
        this
    }

    /// Returns the underlying ostream.
    #[inline]
    pub unsafe fn stream(this: *mut Self) -> *mut ostream { (*this).stream }

    /// Returns true if and only if the listener is interested in an explanation
    /// of the match result.  A matcher's MatchAndExplain() method can use
    /// this information to avoid generating the explanation when no one
    /// intends to hear it.
    #[inline]
    pub unsafe fn is_interested(this: *const Self) -> bool { !(*this).stream.is_null() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchResultListenerVtable {
    pub destroy: unsafe fn(*mut MatchResultListener),
    pub delete: unsafe fn(*mut MatchResultListener),
}

pub static MATCH_RESULT_LISTENER_VTABLE: rt::Const<(rt::VTable<MatchResultListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatchResultListenerVtable {
            destroy: MatchResultListener::destroy,
            delete: |p0| unsafe {
                MatchResultListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

rt::forward!(MatchResultListener as node_test_utils::Shl<*const i8>: shl(this: *mut Self, x: *const *const i8) -> *mut Self = Self::shl_3::<*const i8, CharTraitsI8>);
rt::forward!(MatchResultListener as node_test_utils::Shl<Handle<HeapObject>>: shl(this: *mut Self, x: *const Handle<HeapObject>) -> *mut Self = Self::shl_3::<Handle<HeapObject>, HeapObject>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<*const CallDescriptor>: shl(this: *mut Self, x: *const *const CallDescriptor) -> *mut Self = Self::shl_call_descriptor);
rt::forward!(MatchResultListener as node_test_utils::Shl<f64>: shl(this: *mut Self, x: *const f64) -> *mut Self = Self::shl::<f64>);
rt::forward!(MatchResultListener as node_test_utils::Shl<f32>: shl(this: *mut Self, x: *const f32) -> *mut Self = Self::shl::<f32>);
rt::forward!(MatchResultListener as node_test_utils::Shl<i32>: shl(this: *mut Self, x: *const i32) -> *mut Self = Self::shl::<i32>);
rt::forward!(MatchResultListener as node_test_utils::Shl<isize>: shl(this: *mut Self, x: *const isize) -> *mut Self = Self::shl::<isize>);
rt::forward!(MatchResultListener as node_test_utils::Shl<usize>: shl(this: *mut Self, x: *const usize) -> *mut Self = Self::shl::<usize>);
rt::forward!(MatchResultListener as node_test_utils::Shl<Message>: shl(this: *mut Self, x: *const Message) -> *mut Self = Self::shl_2::<Message>);
rt::forward!(MatchResultListener as node_test_utils::Shl<ContextAccess>: shl(this: *mut Self, x: *const ContextAccess) -> *mut Self = Self::shl_2::<ContextAccess>);
rt::forward!(MatchResultListener as node_test_utils::Shl<ElementAccess>: shl(this: *mut Self, x: *const ElementAccess) -> *mut Self = Self::shl_2::<ElementAccess>);
rt::forward!(MatchResultListener as node_test_utils::Shl<FieldAccess>: shl(this: *mut Self, x: *const FieldAccess) -> *mut Self = Self::shl_2::<FieldAccess>);
rt::forward!(MatchResultListener as node_test_utils::Shl<IfValueParameters>: shl(this: *mut Self, x: *const IfValueParameters) -> *mut Self = Self::shl_2::<IfValueParameters>);
rt::forward!(MatchResultListener as node_test_utils::Shl<ObjectAccess>: shl(this: *mut Self, x: *const ObjectAccess) -> *mut Self = Self::shl_2::<ObjectAccess>);
rt::forward!(MatchResultListener as node_test_utils::Shl<ExternalReference>: shl(this: *mut Self, x: *const ExternalReference) -> *mut Self = Self::shl_4::<ExternalReference>);
rt::forward!(MatchResultListener as node_test_utils::Shl<MachineRepresentation>: shl(this: *mut Self, x: *const MachineRepresentation) -> *mut Self = Self::shl_4::<MachineRepresentation>);
rt::forward!(MatchResultListener as node_test_utils::Shl<MachineType>: shl(this: *mut Self, x: *const MachineType) -> *mut Self = Self::shl_4::<MachineType>);
rt::forward!(MatchResultListener as node_test_utils::Shl<NumberOperationHint>: shl(this: *mut Self, x: *const NumberOperationHint) -> *mut Self = Self::shl_4::<NumberOperationHint>);
rt::forward!(MatchResultListener as node_test_utils::Shl<StackSlotRepresentation>: shl(this: *mut Self, x: *const StackSlotRepresentation) -> *mut Self = Self::shl_4::<StackSlotRepresentation>);
rt::forward!(MatchResultListener as node_test_utils::Shl<StoreRepresentation>: shl(this: *mut Self, x: *const StoreRepresentation) -> *mut Self = Self::shl_4::<StoreRepresentation>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<*mut Node>: shl(this: *mut Self, x: *const *mut Node) -> *mut Self = Self::shl_node);

impl MatchResultListener {
    /// Makes this class abstract.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

/// An instance of a subclass of this knows how to describe itself as a
/// matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherDescriberInterface {
    pub vptr: *const rt::Table,
}

impl MatcherDescriberInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: rt::table!(MATCHER_DESCRIBER_INTERFACE_VTABLE) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Describes this matcher to an ostream.  The function should print
    /// a verb phrase that describes the property a value matching this
    /// matcher should have.  The subject of the verb phrase is the value
    /// being matched.  For example, the DescribeTo() method of the Gt(7)
    /// matcher prints "is greater than 7".
    #[inline(always)]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        ((**(this as *const *const MatcherDescriberInterfaceVtable)).describe_to)(this, os)
    }

    #[inline(always)]
    pub unsafe fn dyn_describe_negation_to(this: *const Self, os: *mut ostream) {
        ((**(this as *const *const MatcherDescriberInterfaceVtable)).describe_negation_to)(this, os)
    }

    /// Describes the negation of this matcher to an ostream.  For
    /// example, if the description of this matcher is "is greater than
    /// 7", the negated description could be "is not greater than 7".
    /// You are not required to override this when implementing
    /// MatcherInterface, but it is highly advised so that your matcher
    /// can produce good error messages.
    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"not (".as_ptr());
        Self::describe_to(this, os);
        print_str(os, c")".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherDescriberInterfaceVtable {
    pub destroy: unsafe fn(*mut MatcherDescriberInterface),
    pub delete: unsafe fn(*mut MatcherDescriberInterface),
    pub describe_to: unsafe fn(*const MatcherDescriberInterface, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherDescriberInterface, *mut ostream),
}

pub static MATCHER_DESCRIBER_INTERFACE_VTABLE: rt::Const<(rt::VTable<MatcherDescriberInterfaceVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherDescriberInterfaceVtable {
            destroy: MatcherDescriberInterface::destroy,
            delete: |p0| unsafe {
                MatcherDescriberInterface::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: MatcherDescriberInterface::describe_negation_to,
        },
    },));

rt::forward!(MatcherDescriberInterface as DescribeTo_2: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
rt::forward!(MatcherDescriberInterface as DescribeNegationTo: describe_negation_to(this: *const Self, os: *mut ostream) = Self::describe_negation_to);

/// The implementation of a matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherInterface<T> {
    pub base: MatcherDescriberInterface,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> MatcherInterface<T> {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const MatcherInterfaceVtable<T>)).delete)(this) }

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
    pub unsafe fn match_and_explain(this: *const Self, x: T, listener: *mut MatchResultListener) -> bool {
        ((**(this as *const *const MatcherInterfaceVtable<T>)).match_and_explain)(this, x, listener)
    }
}

impl<T: Copy> Delete<(), (), ()> for MatcherInterface<T> {
    #[inline(always)]
    unsafe fn delete(this: *mut Self) { MatcherInterface::<T>::delete(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherInterfaceVtable<T> {
    pub destroy: unsafe fn(*mut MatcherInterface<T>),
    pub delete: unsafe fn(*mut MatcherInterface<T>),
    pub describe_to: unsafe fn(*const MatcherInterface<T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherInterface<T>, *mut ostream),
    pub match_and_explain: unsafe fn(*const MatcherInterface<T>, T, *mut MatchResultListener) -> bool,
}

/// A match result listener that ignores the explanation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyMatchResultListener {
    pub base: MatchResultListener,
}

impl DummyMatchResultListener {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MatchResultListener::destroy(this as *mut MatchResultListener); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatchResultListener::new(std::ptr::null_mut::<ostream>()) };
        this.base.vptr = rt::table!(DUMMY_MATCH_RESULT_LISTENER_VTABLE);
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyMatchResultListenerVtable {
    pub destroy: unsafe fn(*mut DummyMatchResultListener),
    pub delete: unsafe fn(*mut DummyMatchResultListener),
}

impl rt::Destroy for DummyMatchResultListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut DummyMatchResultListener) { DummyMatchResultListener::destroy(this) }
}

pub static DUMMY_MATCH_RESULT_LISTENER_VTABLE: rt::Const<(rt::VTable<DummyMatchResultListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DummyMatchResultListenerVtable {
            destroy: DummyMatchResultListener::destroy,
            delete: |p0| unsafe {
                DummyMatchResultListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPayloadBase {
    pub ref_: atomic<i32, AtomicBaseTrue<i32>>,
}

impl SharedPayloadBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { ref_: atomic::<i32, AtomicBaseTrue<i32>>::from_d(1) } }

    #[inline]
    pub unsafe fn ref_(this: *mut Self) {
        AtomicBaseTrue::<i32>::fetch_add(&raw mut (*this).ref_.base, 1, MEMORY_ORDER_RELAXED);
    }

    #[inline]
    pub unsafe fn unref(this: *mut Self) -> bool {
        AtomicBaseTrue::<i32>::fetch_sub(&raw mut (*this).ref_.base, 1, MEMORY_ORDER_ACQ_REL) == 1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPayload<T> {
    pub base: SharedPayloadBase,
    pub value: T,
}

impl<T: Copy> SharedPayload<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        <T as v8_maybe::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn from_move(v: *mut T) -> Self
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self { base: SharedPayloadBase::new(), value: <T as NewWithZone<*mut T, (), false, (), (), false>>::new(v) }
    }
}

pub type SharedPayloadI32 = SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const span<i32, *const i32>>>>;

pub type SharedPayloadU32 = SharedPayload<UniquePtrDefaultDelete<MatcherInterface<*const BitMask<u32, 16>>>>;

impl SharedPayload<EqMatcher<string>> {
    #[inline]
    pub unsafe fn destroy_with_shared_string_eq_matcher(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

#[cfg(feature = "unittests")]
rt::forward!(SharedPayload<EqMatcher<string>> as NewWithV<*const EqMatcher<string>>: new(v: *const EqMatcher<string>) -> Self = SharedPayload::<EqMatcher<string>>::new);

impl<T: Copy> NewWithV<*mut T> for SharedPayload<T>
where
    T: NewWithZone<*mut T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(v: *mut T) -> Self { SharedPayload::<T>::from_move(v) }
}

/// An internal class for implementing Matcher<T>, which will derive
/// from it.  We put functionalities common to all Matcher<T>
/// specializations here to avoid code duplication.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase<T, U = T> {
    pub base: MatcherDescriberInterface,
    pub vtable: *const MatcherBaseVTable<T, U>,
    pub buffer: MatcherBaseBuffer<T>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MatcherBaseUseCounterFeature = MatcherBase<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherBaseI32Span = MatcherBase<*const span<i32, *const i32>, span<i32, *const i32>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseIdleTask = MatcherBase<
    *const TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
    TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseTaskTuple = MatcherBase<
    *const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseIsolate = MatcherBase<*const TupleIsolateLocal<Local<Object>>, TupleIsolateLocal<Local<Object>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseIsolate_2 =
    MatcherBase<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>;

pub type MatcherBaseNode = MatcherBase<*const tuple<*mut Node, *mut Node, u32>, tuple<*mut Node, *mut Node, u32>>;

pub type MatcherBaseNode_2 = MatcherBase<
    *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

pub type MatcherBaseNode_3 = MatcherBase<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherBaseTask =
    MatcherBase<*const unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>>;

pub type MatcherBaseI32Vector = MatcherBase<*const vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

pub type MatcherBaseString = MatcherBase<*const vector<string, allocator<string>>, vector<string, allocator<string>>>;

pub type MatcherBaseU8 = MatcherBase<*const vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

pub type MatcherBaseU16 = MatcherBase<*const vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

pub type MatcherBaseU32 = MatcherBase<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub type MatcherBaseUsize = MatcherBase<*const BitMask<usize, 8, 3>, BitMask<usize, 8, 3>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseVTable<T, U = T> {
    pub match_and_explain: Option<unsafe fn(*const MatcherBase<T, U>, *const U, *mut MatchResultListener) -> bool>,
    pub describe: Option<unsafe fn(*const MatcherBase<T, U>, *mut ostream, bool)>,
    /// Returns the captured object if it implements the interface, otherwise
    /// returns the MatcherBase itself.
    pub get_describer: Option<unsafe fn(*const MatcherBase<T, U>) -> *const MatcherDescriberInterface>,
    /// Called on shared instances when the reference count reaches 0.
    pub shared_destroy: Option<unsafe fn(*mut SharedPayloadBase)>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseBuffer<T> {
    /// Add some types to give Buffer some common alignment/size use cases.
    pub ptr: *mut rt::c_void,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> MatcherBaseBuffer<T> {
    #[inline(always)]
    pub unsafe fn d(&self) -> *mut f64 { &raw const self.ptr as *mut f64 }

    #[inline(always)]
    pub unsafe fn i(&self) -> *mut isize { &raw const self.ptr as *mut isize }

    /// And add one for the out-of-line cases.
    #[inline(always)]
    pub unsafe fn shared(&self) -> *mut *mut SharedPayloadBase { &raw const self.ptr as *mut *mut SharedPayloadBase }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseValuePolicy<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

impl<T: Copy, M: Copy> MatcherBaseValuePolicy<T, M> {
    #[inline]
    pub unsafe fn get<U: Copy>(m: *const MatcherBase<T, U>) -> *const M {
        // When inlined along with Init, need to be explicit to avoid violating
        // strict aliasing rules.
        let ptr = &raw const (*m).buffer as *const M;
        ptr
    }
}

impl<T: Copy, U: Copy> MatcherBaseValuePolicy<T, EqMatcher<U>> {
    #[inline]
    pub unsafe fn init<V: Copy>(m: *mut MatcherBase<T, V>, impl_: EqMatcher<U>) {
        rt::new_at(&raw mut (*m).buffer as *mut EqMatcher<U>, impl_);
    }
}

impl<T: Copy> MatcherBaseValuePolicy<T, AnythingMatcher> {
    #[inline]
    pub unsafe fn init<U: Copy>(m: *mut MatcherBase<T, U>, impl_: AnythingMatcher) {
        &raw mut (*m).buffer as *mut AnythingMatcher;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseValuePolicyEqMatcher<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

impl<T: Copy, U: Copy> MatcherBaseValuePolicyEqMatcher<T, EqMatcher<U>> {
    #[inline]
    pub unsafe fn get<V: Copy>(m: *const MatcherBase<T, V>) -> *const EqMatcher<U> {
        &raw const (*(*(*m).buffer.shared() as *mut SharedPayload<EqMatcher<U>>)).value
    }
}

impl<T: Copy> MatcherBaseValuePolicyEqMatcher<T, EqMatcher<string>> {
    #[inline]
    pub unsafe fn init<U: Copy, V: Copy>(m: *mut MatcherBase<T, U>, arg: V)
    where
        SharedPayload<EqMatcher<string>>: NewWithV<V>,
    {
        *(*m).buffer.shared() = rt::new_at(
            rt::operator_new(size_of::<SharedPayload<EqMatcher<string>>>()) as *mut SharedPayload<EqMatcher<string>>,
            <SharedPayload<EqMatcher<string>> as NewWithV<V>>::new(arg),
        ) as *mut SharedPayloadBase;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseValuePolicyPtr<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

impl<T: Copy, U: Copy> MatcherBaseValuePolicyPtr<T, *const MatcherInterface<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get<V: Copy>(m: *const MatcherBase<T, V>) -> *const MatcherInterface<U> {
        (*(*(*m).buffer.shared() as *mut SharedPayload<UniquePtrDefaultDelete<MatcherInterface<U>>>)).value.deref()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init<V: Copy>(m: *mut MatcherBase<T, V>, impl_: *const MatcherInterface<U>)
    where
        UniquePtrDefaultDelete<MatcherInterface<U>>: rt::Destroy,
    {
        *(*m).buffer.shared() = rt::new_at(
            rt::operator_new(size_of::<SharedPayload<UniquePtrDefaultDelete<MatcherInterface<U>>>>())
                as *mut SharedPayload<UniquePtrDefaultDelete<MatcherInterface<U>>>,
            SharedPayload::<UniquePtrDefaultDelete<MatcherInterface<U>>>::from_move(
                &mut rt::scoped(UniquePtrDefaultDelete::<MatcherInterface<U>>::with_p(impl_)).0,
            ),
        ) as *mut SharedPayloadBase;
    }
}

impl<T: Copy, U: Copy> MatcherBase<T, U> {
    /// Returns true if and only if the matcher matches x; also explains the
    /// match result to 'listener'.
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const U, listener: *mut MatchResultListener) -> bool {
        if !is_true(!(*this).vtable.is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    228,
                );
                print_str(GTestLog::get_stream(t.live()), c"Condition vtable_ != nullptr failed. ".as_ptr());
            }
        }
        rt::known((*(*this).vtable).match_and_explain)(this, x, listener)
    }

    /// Returns true if and only if this matcher matches x.
    #[inline]
    pub unsafe fn matches(this: *const Self, x: *const U) -> bool {
        rt::scoped!(DummyMatchResultListener, dummy = DummyMatchResultListener::new());
        Self::match_and_explain(this, x, &raw mut dummy as *mut MatchResultListener)
    }

    /// Describes this matcher to an ostream.
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        if !is_true(!(*this).vtable.is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                print_str(GTestLog::get_stream(t.live()), c"Condition vtable_ != nullptr failed. ".as_ptr());
            }
        }
        rt::known((*(*this).vtable).describe)(this, os, false);
    }

    /// Describes the negation of this matcher to an ostream.
    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        if !is_true(!(*this).vtable.is_null()) {
            {
                rt::temp!(t, GTestLog);
                GTestLog::construct(
                    t.p(),
                    GTestLogSeverity::GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                print_str(GTestLog::get_stream(t.live()), c"Condition vtable_ != nullptr failed. ".as_ptr());
            }
        }
        rt::known((*(*this).vtable).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::dispose(this);
        (*this).vtable = (*other).vtable;
        (*this).buffer = (*other).buffer;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<T, U>>();
        this
    }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> bool {
        !(*this).vtable.is_null() && (*(*this).vtable).shared_destroy.is_some()
    }

    /// If the implementation uses a listener, call that.
    #[inline]
    pub unsafe fn match_and_explain_impl<V: Copy, P: Copy>(
        m: *const Self,
        value: U,
        listener: *mut MatchResultListener,
    ) -> bool
    where
        ComparisonBase<V>: MatchAndExplain<U>,
        P: Get<T, U, EqMatcher<V>>,
    {
        <ComparisonBase<V> as MatchAndExplain<U>>::match_and_explain(
            <P as Get<T, U, EqMatcher<V>>>::get(m) as *const ComparisonBase<V>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_impl<V: Copy, W: Copy, X: Copy>(m: *const Self, os: *mut ostream, negation: bool)
    where
        W: DescribeTo<X>,
    {
        if negation {
            MatcherDescriberInterface::dyn_describe_negation_to(
                MatcherBaseValuePolicyPtr::<T, *const MatcherInterface<V>>::get::<U>(m)
                    as *const MatcherDescriberInterface,
                os,
            );
        } else {
            <W as DescribeTo<X>>::describe_to(
                MatcherBaseValuePolicyPtr::<T, *const MatcherInterface<V>>::get::<U>(m) as *const W,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_eq_matcher_2(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<U>::describe_negation_to_ostream_2(
                MatcherBaseValuePolicy::<T, EqMatcher<U>>::get::<U>(m) as *const ComparisonBase<U>,
                os,
            );
        } else {
            ComparisonBase::<U>::describe_to_ostream_2(
                MatcherBaseValuePolicy::<T, EqMatcher<U>>::get::<U>(m) as *const ComparisonBase<U>,
                os,
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_impl_matcher_interface(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            MatcherDescriberInterface::dyn_describe_negation_to(
                MatcherBaseValuePolicyPtr::<T, *const MatcherInterface<*const U>>::get::<U>(m)
                    as *const MatcherDescriberInterface,
                os,
            );
        } else {
            MatcherDescriberInterface::describe_to(
                MatcherBaseValuePolicyPtr::<T, *const MatcherInterface<*const U>>::get::<U>(m)
                    as *const MatcherDescriberInterface,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_value_policy<V: Copy, P: Copy, W: Copy>(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) where
        V: DescribeNegationTo + DescribeTo_2,
        P: Get<T, U, W>,
    {
        if negation {
            <V as DescribeNegationTo>::describe_negation_to(<P as Get<T, U, W>>::get(m) as *const V, os);
        } else {
            <V as DescribeTo_2>::describe_to(<P as Get<T, U, W>>::get(m) as *const V, os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_eq_matcher<V: Copy>(m: *const Self, os: *mut ostream, negation: bool)
    where
        ostream: Shl<V>,
    {
        if negation {
            ComparisonBase::<V>::describe_negation_to_ostream(
                MatcherBaseValuePolicy::<T, EqMatcher<V>>::get::<U>(m) as *const ComparisonBase<V>,
                os,
            );
        } else {
            ComparisonBase::<V>::describe_to_ostream(
                MatcherBaseValuePolicy::<T, EqMatcher<V>>::get::<U>(m) as *const ComparisonBase<V>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_string(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<string>::describe_negation_to_string(
                MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<string>>::get::<U>(m) as *const ComparisonBase<string>,
                os,
            );
        } else {
            ComparisonBase::<string>::describe_to_string(
                MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<string>>::get::<U>(m) as *const ComparisonBase<string>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            (*MatcherBaseValuePolicy::<T, AnythingMatcher>::get::<U>(m)).describe_negation_to(os);
        } else {
            (*MatcherBaseValuePolicy::<T, AnythingMatcher>::get::<U>(m)).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl<V: Copy, W: Copy, const N: usize, P: Copy>(
        m: *const Self,
    ) -> *const MatcherDescriberInterface
    where
        *mut tuple_2_2<*const Self, *const V>: GetWithT<W, N>,
        P: Get<T, U, V>,
    {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *<*mut tuple_2_2<*const Self, *const V> as GetWithT<W, N>>::get(&mut make_tuple_2::<
            *const MatcherBase<T, U>,
            *const V,
            tuple_2_2<*const MatcherBase<T, U>, *const V>,
            *const MatcherBase<T, U>,
            *const V,
        >(m, <P as Get<T, U, V>>::get(m))) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn dispose(this: *mut Self) {
        if Self::is_shared(this) && SharedPayloadBase::unref(*(*this).buffer.shared()) {
            rt::known((*(*this).vtable).shared_destroy)(*(*this).buffer.shared());
        }
    }

    #[inline]
    pub unsafe fn init<V: Copy, W: Copy>(this: *mut Self, m: *mut V)
    where
        Self: GetVTable<T, U, W>,
        W: InitMatcherBase<T, U, V>,
    {
        (*this).vtable = <Self as GetVTable<T, U, W>>::get_v_table(this);
        <W as InitMatcherBase<T, U, V>>::init(this, *m);
    }

    #[inline]
    pub unsafe fn init_2<V: Copy>(this: *mut Self, m: *const V)
    where
        Self: GetVTable<T, U, MatcherBaseValuePolicy<T, V>>,
        MatcherBaseValuePolicy<T, V>: InitMatcherBase<T, U, V>,
    {
        (*this).vtable = <Self as GetVTable<T, U, MatcherBaseValuePolicy<T, V>>>::get_v_table(this);
        <MatcherBaseValuePolicy<T, V> as InitMatcherBase<T, U, V>>::init(this, *m);
    }

    #[inline]
    pub unsafe fn init_eq_matcher<V: Copy, W: Copy, M: Copy>(this: *mut Self, m: V)
    where
        Self: GetVTable<T, U, MatcherBaseValuePolicyEqMatcher<T, EqMatcher<W>>>,
        MatcherBaseValuePolicyEqMatcher<T, EqMatcher<W>>: InitString<T, U, V, M>,
    {
        (*this).vtable = <Self as GetVTable<T, U, MatcherBaseValuePolicyEqMatcher<T, EqMatcher<W>>>>::get_v_table(this);
        <MatcherBaseValuePolicyEqMatcher<T, EqMatcher<W>> as InitString<T, U, V, M>>::init(this, m);
    }
}

impl MatcherBase<*const string, string> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const string, string>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const string>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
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
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<*const string, string>>();
        this
    }

    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_string_string(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<string>::match_and_explain(
            MatcherBaseValuePolicyEqMatcher::<*const string, EqMatcher<string>>::get::<string>(m)
                as *const ComparisonBase<string>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn describe_impl_by_pointer_string_eq_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_string(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_eq_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<string>,
            MatcherBase<*const string, string>,
            0,
            MatcherBaseValuePolicyEqMatcher<*const string, EqMatcher<string>>,
        >(m)
    }
}

impl MatcherBase<*const string_view, string_view> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<*const string_view, string_view>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const string_view>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const string_view, string_view>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const string_view>);
        // NOLINT
        Self::init_eq_matcher::<*mut EqMatcher<string>, string, EqMatcher<string>>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_string_view(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_string(
        p0: *const Self,
        p1: *const string_view,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<string, MatcherBaseValuePolicyEqMatcher<*const string_view, EqMatcher<string>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn describe_impl_by_pointer_string_view(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_string(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_view(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<string>,
            MatcherBase<*const string_view, string_view>,
            0,
            MatcherBaseValuePolicyEqMatcher<*const string_view, EqMatcher<string>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const string_view, string_view> {
        V_TABLE_STRING_VIEW.p()
    }
}

impl MatcherBase<string> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<string>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<string>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_BASIC_STRING_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_BASIC_STRING_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<string>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<string>);
        // NOLINT
        Self::init_eq_matcher::<*mut EqMatcher<string>, string, EqMatcher<string>>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_string_basic_string(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_BASIC_STRING_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_string_basic_string(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<string>::match_and_explain(
            MatcherBaseValuePolicyEqMatcher::<string, EqMatcher<string>>::get::<string>(m)
                as *const ComparisonBase<string>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    pub unsafe fn describe_impl_by_pointer_string_eq_matcher(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_string(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_eq_matcher(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<string>,
            MatcherBase<string>,
            0,
            MatcherBaseValuePolicyEqMatcher<string, EqMatcher<string>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<string> { V_TABLE_STRING_BASIC_STRING.p() }
}

impl MatcherBase<string_view> {
    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTable<string_view>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<string_view>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn construct_from_m(this: *mut Self, m: *mut EqMatcher<string>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<string_view>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<string_view>);
        // NOLINT
        Self::init_eq_matcher::<*mut EqMatcher<string>, string, EqMatcher<string>>(this, m);
    }

    #[inline]
    pub unsafe fn destroy_string_view_basic_string_view(this: *mut Self) {
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
        Self::dispose(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_string(
        p0: *const Self,
        p1: *const string_view,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<string, MatcherBaseValuePolicyEqMatcher<string_view, EqMatcher<string>>>(
            p0, *p1, p2,
        )
    }

    pub unsafe fn describe_impl_by_pointer_string_view(m: *const Self, os: *mut ostream, negation: bool) {
        Self::describe_impl_string(m, os, negation)
    }

    pub unsafe fn get_describer_impl_by_pointer_string_view(m: *const Self) -> *const MatcherDescriberInterface {
        Self::get_describer_impl::<
            EqMatcher<string>,
            MatcherBase<string_view>,
            0,
            MatcherBaseValuePolicyEqMatcher<string_view, EqMatcher<string>>,
        >(m)
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<string_view> {
        V_TABLE_STRING_VIEW_BASIC_STRING_VIEW.p()
    }
}

impl<T: Copy> MatcherBase<*const T, T> {
    /// Returns the describer for this matcher object; retains ownership
    /// of the describer, which is only guaranteed to be alive when
    /// this matcher object is alive.
    #[inline]
    pub unsafe fn get_describer(this: *const Self) -> *const MatcherDescriberInterface {
        if (*this).vtable.is_null() {
            return std::ptr::null::<MatcherDescriberInterface>();
        }
        rt::known((*(*this).vtable).get_describer)(this)
    }
}

impl MatcherBase<f64> {
    /// Constructs a matcher from its implementation.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self, mut impl_: *const MatcherInterface<U>)
    where
        UniquePtrDefaultDelete<MatcherInterface<U>>: rt::Destroy,
        f64: VTable_3<MatcherBaseValuePolicyPtr<f64, *const MatcherInterface<U>>>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_F64_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<f64>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<f64>);
        Self::init::<*const MatcherInterface<U>, MatcherBaseValuePolicyPtr<f64, *const MatcherInterface<U>>>(
            this,
            &raw mut impl_,
        );
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<f64>
    where
        f64: VTable_3<P>,
    {
        <f64 as VTable_3<P>>::value().p()
    }
}

impl MatcherBase<*mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self, mut impl_: *const MatcherInterface<U>)
    where
        UniquePtrDefaultDelete<MatcherInterface<U>>: rt::Destroy,
        *mut Node: VTable<MatcherBaseValuePolicyPtr<*mut Node, *const MatcherInterface<U>>>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*mut Node>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*mut Node>);
        Self::init::<*const MatcherInterface<U>, MatcherBaseValuePolicyPtr<*mut Node, *const MatcherInterface<U>>>(
            this,
            &raw mut impl_,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy, U: Copy>(this: *mut Self, m: T)
    where
        Self: Init<T, M, U>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*mut Node>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*mut Node>);
        // NOLINT
        <Self as Init<T, M, U>>::init(this, m);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*mut Node>
    where
        *mut Node: VTable<P>,
    {
        <*mut Node as VTable<P>>::value().p()
    }
}

impl MatcherBase<*const string, string> {
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy>(this: *mut Self, m: T)
    where
        SharedPayload<EqMatcher<string>>: NewWithV<T>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_STRING_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const string, string>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const string>);
        // NOLINT
        Self::init_eq_matcher::<T, string, M>(this, m);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*const string, string>
    where
        *const string: VTable_4<P>,
    {
        <*const string as VTable_4<P>>::value().p()
    }
}

impl MatcherBase<*mut Isolate> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy, U: Copy>(this: *mut Self, m: T)
    where
        Self: Init<T, M, U>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_ISOLATE_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*mut Isolate>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*mut Isolate>);
        // NOLINT
        <Self as Init<T, M, U>>::init(this, m);
    }

    #[inline]
    pub unsafe fn get_v_table<T: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*mut Isolate>
    where
        *mut Isolate: VTable_5<MatcherBaseValuePolicy<*mut Isolate, T>>,
    {
        <*mut Isolate as VTable_5<MatcherBaseValuePolicy<*mut Isolate, T>>>::value().p()
    }
}

impl MatcherBase<*const *mut Node, *mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy>(this: *mut Self, m: *mut EqMatcher<*mut T>)
    where
        *const *mut Node: VTable_2<MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut T>>>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = rt::table!(MATCHER_BASE_NODE_2_VTABLE);
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut Node, *mut Node>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const *mut Node>);
        // NOLINT
        Self::init::<EqMatcher<*mut T>, MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut T>>>(this, m);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*const *mut Node, *mut Node>
    where
        *const *mut Node: VTable_2<P>,
    {
        <*const *mut Node as VTable_2<P>>::value().p()
    }
}

impl<T: Copy> MatcherBase<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface(
        m: *const Self,
        value: T,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatcherInterface::<T>::match_and_explain(
            MatcherBaseValuePolicyPtr::<T, *const MatcherInterface<T>>::get::<T>(m),
            value,
            listener,
        )
    }
}

impl MatcherBase<*const f64, f64> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*const f64, f64>
    where
        *const f64: VTable_6<P>,
    {
        <*const f64 as VTable_6<P>>::value().p()
    }
}

impl MatcherBase<*const i32, i32> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*const i32, i32>
    where
        *const i32: VTable_10<P>,
    {
        <*const i32 as VTable_10<P>>::value().p()
    }
}

impl MatcherBase<*const TryAbortResult, TryAbortResult> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const TryAbortResult, TryAbortResult>
    where
        *const TryAbortResult: VTable_7<P>,
    {
        <*const TryAbortResult as VTable_7<P>>::value().p()
    }
}

impl MatcherBase<GCConfig> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<GCConfig>
    where
        GCConfig: VTable_9<P>,
    {
        <GCConfig as VTable_9<P>>::value().p()
    }
}

impl MatcherBase<f32> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<f32>
    where
        f32: VTable_8<P>,
    {
        <f32 as VTable_8<P>>::value().p()
    }
}

pub static V_TABLE_STRING_VIEW: rt::Const<MatcherBaseVTable<*const string_view, string_view>> =
    rt::Const::new(MatcherBaseVTable::<*const string_view, string_view> {
        match_and_explain: Some(MatcherBase::<*const string_view, string_view>::match_and_explain_impl_plain_string),
        describe: Some(MatcherBase::<*const string_view, string_view>::describe_impl_by_pointer_string_view),
        get_describer: Some(MatcherBase::<*const string_view, string_view>::get_describer_impl_by_pointer_string_view),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_with_shared_string_eq_matcher),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STRING_VIEW_BASIC_STRING_VIEW: rt::Const<MatcherBaseVTable<string_view>> =
    rt::Const::new(MatcherBaseVTable::<string_view, string_view> {
        match_and_explain: Some(<MatcherBase<string_view>>::match_and_explain_impl_plain_string),
        describe: Some(<MatcherBase<string_view>>::describe_impl_by_pointer_string_view),
        get_describer: Some(<MatcherBase<string_view>>::get_describer_impl_by_pointer_string_view),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_with_shared_string_eq_matcher),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STRING: rt::Const<MatcherBaseVTable<*const string, string>> =
    rt::Const::new(MatcherBaseVTable::<*const string, string> {
        match_and_explain: Some(MatcherBase::<*const string, string>::match_and_explain_impl_string_string),
        describe: Some(MatcherBase::<*const string, string>::describe_impl_by_pointer_string_eq_matcher),
        get_describer: Some(MatcherBase::<*const string, string>::get_describer_impl_by_pointer_string_eq_matcher),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_with_shared_string_eq_matcher),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STRING_BASIC_STRING: rt::Const<MatcherBaseVTable<string>> =
    rt::Const::new(MatcherBaseVTable::<string, string> {
        match_and_explain: Some(<MatcherBase<string>>::match_and_explain_impl_string_basic_string),
        describe: Some(<MatcherBase<string>>::describe_impl_by_pointer_string_eq_matcher),
        get_describer: Some(<MatcherBase<string>>::get_describer_impl_by_pointer_string_eq_matcher),
        shared_destroy: Some(SharedPayload::<EqMatcher<string>>::destroy_with_shared_string_eq_matcher),
        _of: std::marker::PhantomData,
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseVtable<T, U = T> {
    pub destroy: unsafe fn(*mut MatcherBase<T, U>),
    pub delete: unsafe fn(*mut MatcherBase<T, U>),
    pub describe_to: unsafe fn(*const MatcherBase<T, U>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherBase<T, U>, *mut ostream),
    pub _of: std::marker::PhantomData<T>,
}

pub type MatcherBaseVtableUseCounterFeature =
    MatcherBaseVtable<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherBaseVtableI32Span = MatcherBaseVtable<*const span<i32, *const i32>, span<i32, *const i32>>;

pub static MATCHER_BASE_STRING_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<*const string, string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<*const string, string> {
            destroy: MatcherBase::<*const string, string>::destroy_string,
            delete: |p0| unsafe {
                MatcherBase::<*const string, string>::destroy_string(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBase::<*const string, string>::describe_to_by_pointer,
            describe_negation_to: MatcherBase::<*const string, string>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_STRING_VIEW_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtable<*const string_view, string_view>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtable::<*const string_view, string_view> {
        destroy: MatcherBase::<*const string_view, string_view>::destroy_string_view,
        delete: |p0| unsafe {
            MatcherBase::<*const string_view, string_view>::destroy_string_view(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBase::<*const string_view, string_view>::describe_to_by_pointer,
        describe_negation_to: MatcherBase::<*const string_view, string_view>::describe_negation_to_by_pointer,
        _of: std::marker::PhantomData,
    },
},));

#[cfg(feature = "unittests")]
pub type MatcherBaseVtableIdleTask = MatcherBaseVtable<
    *const TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
    TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVtableTaskTuple = MatcherBaseVtable<
    *const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVtableIsolate =
    MatcherBaseVtable<*const TupleIsolateLocal<Local<Object>>, TupleIsolateLocal<Local<Object>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVtableIsolate_2 =
    MatcherBaseVtable<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>;

pub type MatcherBaseVtableNode =
    MatcherBaseVtable<*const tuple<*mut Node, *mut Node, u32>, tuple<*mut Node, *mut Node, u32>>;

pub type MatcherBaseVtableNode_2 = MatcherBaseVtable<
    *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

pub type MatcherBaseVtableNode_3 =
    MatcherBaseVtable<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherBaseVtableTask =
    MatcherBaseVtable<*const unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>>;

pub type MatcherBaseVtableI32Vector =
    MatcherBaseVtable<*const vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

pub type MatcherBaseVtableString =
    MatcherBaseVtable<*const vector<string, allocator<string>>, vector<string, allocator<string>>>;

pub type MatcherBaseVtableU8 = MatcherBaseVtable<*const vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

pub type MatcherBaseVtableU16 = MatcherBaseVtable<*const vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

pub type MatcherBaseVtableU32 = MatcherBaseVtable<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub type MatcherBaseVtableUsize = MatcherBaseVtable<*const BitMask<usize, 8, 3>, BitMask<usize, 8, 3>>;

pub static MATCHER_BASE_STRING_BASIC_STRING_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<string, string> {
            destroy: <MatcherBase<string>>::destroy_string_basic_string,
            delete: |p0| unsafe {
                <MatcherBase<string>>::destroy_string_basic_string(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<string>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<string>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub static MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtable<string_view>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtable::<string_view, string_view> {
            destroy: <MatcherBase<string_view>>::destroy_string_view_basic_string_view,
            delete: |p0| unsafe {
                <MatcherBase<string_view>>::destroy_string_view_basic_string_view(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<string_view>>::describe_to_by_pointer,
            describe_negation_to: <MatcherBase<string_view>>::describe_negation_to_by_pointer,
            _of: std::marker::PhantomData,
        },
    },));

pub trait Init<T, M, U>: Sized {
    unsafe fn init(this: *mut Self, m: T);
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const string, string> as Construct<*const EqMatcher<*const i8>, *const EqMatcher<*const i8>>: construct(this: *mut Self, m: *const EqMatcher<*const i8>) = MatcherBase::<*const string, string>::construct_from_m_str);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const string, string> as Construct<*const EqMatcher<string>, *const EqMatcher<string>>: construct(this: *mut Self, m: *const EqMatcher<string>) = Self::construct_from_m::<*const EqMatcher<string>, *const EqMatcher<string>>);
rt::forward!(MatcherBase<*const string, string> as Construct<*mut EqMatcher<string>, EqMatcher<string>>: construct(this: *mut Self, m: *mut EqMatcher<string>) = Self::construct_from_m::<*mut EqMatcher<string>, EqMatcher<string>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TupleEmbedderStackState, TupleEmbedderStackState> as Destroy_2: destroy(this: *mut Self) = MatcherBase::<*const TupleEmbedderStackState, TupleEmbedderStackState>::destroy_embedder_stack_state_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseIdleTask as Destroy_2: destroy(this: *mut Self) = Self::destroy_idle_task_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TupleTask, TupleTask> as Destroy_2: destroy(this: *mut Self) = MatcherBase::<*const TupleTask, TupleTask>::destroy_task_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TupleFnFunctionRef, TupleFnFunctionRef> as Destroy_2: destroy(this: *mut Self) = MatcherBase::<*const TupleFnFunctionRef, TupleFnFunctionRef>::destroy_fn_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseNode as Destroy_2: destroy(this: *mut Self) = Self::destroy_node_tuple);

pub type MatcherBaseVTableUseCounterFeature =
    MatcherBaseVTable<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherBaseVTableI32Span = MatcherBaseVTable<*const span<i32, *const i32>, span<i32, *const i32>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVTableIdleTask = MatcherBaseVTable<
    *const TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
    TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVTableTaskTuple = MatcherBaseVTable<
    *const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVTableIsolate =
    MatcherBaseVTable<*const TupleIsolateLocal<Local<Object>>, TupleIsolateLocal<Local<Object>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVTableIsolate_2 =
    MatcherBaseVTable<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>;

pub type MatcherBaseVTableNode =
    MatcherBaseVTable<*const tuple<*mut Node, *mut Node, u32>, tuple<*mut Node, *mut Node, u32>>;

pub type MatcherBaseVTableNode_2 = MatcherBaseVTable<
    *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

pub type MatcherBaseVTableNode_3 =
    MatcherBaseVTable<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherBaseVTableTask =
    MatcherBaseVTable<*const unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>>;

pub type MatcherBaseVTableI32Vector =
    MatcherBaseVTable<*const vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

pub type MatcherBaseVTableString =
    MatcherBaseVTable<*const vector<string, allocator<string>>, vector<string, allocator<string>>>;

pub type MatcherBaseVTableU8 = MatcherBaseVTable<*const vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

pub type MatcherBaseVTableU16 = MatcherBaseVTable<*const vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

pub type MatcherBaseVTableU32 = MatcherBaseVTable<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub type MatcherBaseVTableUsize = MatcherBaseVTable<*const BitMask<usize, 8, 3>, BitMask<usize, 8, 3>>;

pub trait Get<T, U, V>: Sized {
    unsafe fn get(m: *const MatcherBase<T, U>) -> *const V;
}

pub trait MatchAndExplain<Lhs>: Sized {
    unsafe fn match_and_explain(this: *const Self, lhs: Lhs, p2: *mut ostream) -> bool;
}

pub trait DescribeTo<T>: Sized {
    unsafe fn describe_to(this: *const Self, os: *mut ostream);
}

pub trait DescribeTo_2: Sized {
    unsafe fn describe_to(this: *const Self, os: *mut ostream);
}

pub trait DescribeNegationTo: Sized {
    unsafe fn describe_negation_to(this: *const Self, os: *mut ostream);
}

pub trait GetWithT<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> *mut *const T;
}

pub trait VTable_9<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<GCConfig>>;
}

pub trait VTable_3<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f64>>;
}

pub trait VTable_7<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>>;
}

pub trait VTable_5<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Isolate>>;
}

pub trait VTable<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>>;
}

pub trait VTable_10<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const i32, i32>>;
}

pub trait VTable_4<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const string, string>>;
}

pub trait VTable_2<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>>;
}

pub trait VTable_8<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f32>>;
}

pub trait VTable_6<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const f64, f64>>;
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const *mut i8, *mut i8> as GetVTable<*const *mut i8, *mut i8, MatcherBaseValuePolicyPtr<*const *mut i8, *const MatcherInterface<*const *mut i8>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut i8, *mut i8> = MatcherBase::<*const *mut i8, *mut i8>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const EmbedderStackState, EmbedderStackState> as GetVTable<*const EmbedderStackState, EmbedderStackState, MatcherBaseValuePolicy<*const EmbedderStackState, EqMatcher<EmbedderStackState>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState> = MatcherBase::<*const EmbedderStackState, EmbedderStackState>::get_v_table);

impl<P: Copy> GetVTable<*const f64, f64, P> for MatcherBase<*const f64, f64>
where
    *const f64: VTable_6<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const f64, f64> {
        MatcherBase::<*const f64, f64>::get_v_table::<P>(this)
    }
}

impl<P: Copy> GetVTable<*const i32, i32, P> for MatcherBase<*const i32, i32>
where
    *const i32: VTable_10<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const i32, i32> {
        MatcherBase::<*const i32, i32>::get_v_table::<P>(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature> as GetVTable<*const MapI32UseCounterFeature, MapI32UseCounterFeature, MatcherBaseValuePolicyPtr<*const MapI32UseCounterFeature, *const MatcherInterface<*const MapI32UseCounterFeature>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const MapI32UseCounterFeature, MapI32UseCounterFeature> = MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseUseCounterFeature as GetVTable<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>, MatcherBaseValuePolicyUseCounterFeature>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableUseCounterFeature = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseI32Span as GetVTable<*const span<i32, *const i32>, span<i32, *const i32>, MatcherBaseValuePolicyPtrI32Span>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Span = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const span<i32>, span<i32>> as GetVTable<*const span<i32>, span<i32>, MatcherBaseValuePolicyPtrI32Span_2>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const span<i32>, span<i32>> = MatcherBase::<*const span<i32>, span<i32>>::get_v_table_i32);

impl<P: Copy> GetVTable<*const string, string, P> for MatcherBase<*const string, string>
where
    *const string: VTable_4<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const string, string> {
        MatcherBase::<*const string, string>::get_v_table::<P>(this)
    }
}

rt::forward!(MatcherBase<*const string_view, string_view> as GetVTable<*const string_view, string_view, MatcherBaseValuePolicyEqMatcher<*const string_view, EqMatcher<string>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const string_view, string_view> = MatcherBase::<*const string_view, string_view>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const tuple_0, tuple_0> as GetVTable<*const tuple_0, tuple_0, MatcherBaseValuePolicy<*const tuple_0, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const tuple_0, tuple_0> = MatcherBase::<*const tuple_0, tuple_0>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TupleGCConfig, TupleGCConfig> as GetVTable<*const TupleGCConfig, TupleGCConfig, MatcherBaseValuePolicy<*const TupleGCConfig, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TupleGCConfig, TupleGCConfig> = MatcherBase::<*const TupleGCConfig, TupleGCConfig>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TupleF64, TupleF64> as GetVTable<*const TupleF64, TupleF64, MatcherBaseValuePolicy<*const TupleF64, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TupleF64, TupleF64> = MatcherBase::<*const TupleF64, TupleF64>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseTaskTuple as GetVTable<*const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, MatcherBaseValuePolicyTaskTuple>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableTaskTuple = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const tuple_1_4, tuple_1_4> as GetVTable<*const tuple_1_4, tuple_1_4, MatcherBaseValuePolicy<*const tuple_1_4, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const tuple_1_4, tuple_1_4> = MatcherBase::<*const tuple_1_4, tuple_1_4>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TupleIsolateU32, TupleIsolateU32> as GetVTable<*const TupleIsolateU32, TupleIsolateU32, MatcherBaseValuePolicy<*const TupleIsolateU32, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TupleIsolateU32, TupleIsolateU32> = MatcherBase::<*const TupleIsolateU32, TupleIsolateU32>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseIsolate as GetVTable<*const TupleIsolateLocal<Local<Object>>, TupleIsolateLocal<Local<Object>>, MatcherBaseValuePolicy<*const TupleIsolateLocal<Local<Object>>, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableIsolate = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseIsolate_2 as GetVTable<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, TupleIsolateLocal<Local<SharedArrayBuffer>>, MatcherBaseValuePolicy<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableIsolate_2 = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> as GetVTable<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>, MatcherBaseValuePolicy<*const tuple_1_2<*mut Isolate>, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> = MatcherBase::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseNode_2 as GetVTable<*const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, MatcherBaseValuePolicyNode>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableNode_2 = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseNode_3 as GetVTable<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>, MatcherBaseValuePolicy<*const tuple_2<*mut Node, *mut Node>, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableNode_3 = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>> as GetVTable<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>, MatcherBaseValuePolicy<*const tuple_1_2<*mut Node>, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>> = MatcherBase::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseTask as GetVTable<*const unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>, MatcherBaseValuePolicyPtrTask>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableTask = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const UnorderedSetString, UnorderedSetString> as GetVTable<*const UnorderedSetString, UnorderedSetString, MatcherBaseValuePolicyPtr<*const UnorderedSetString, *const MatcherInterface<*const UnorderedSetString>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const UnorderedSetString, UnorderedSetString> = MatcherBase::<*const UnorderedSetString, UnorderedSetString>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseI32Vector as GetVTable<*const vector<i32, allocator<i32>>, vector<i32, allocator<i32>>, MatcherBaseValuePolicyPtrI32Vector>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Vector = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseString as GetVTable<*const vector<string, allocator<string>>, vector<string, allocator<string>>, MatcherBaseValuePolicyPtrString>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableString = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseU8 as GetVTable<*const vector<u8, allocator<u8>>, vector<u8, allocator<u8>>, MatcherBaseValuePolicyPtrU8>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableU8 = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseU16 as GetVTable<*const vector<u16, allocator<u16>>, vector<u16, allocator<u16>>, MatcherBaseValuePolicyPtrU16>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableU16 = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const u8, u8> as GetVTable<*const u8, u8, MatcherBaseValuePolicy<*const u8, EqMatcher<u8>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u8, u8> = MatcherBase::<*const u8, u8>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const u32, u32> as GetVTable<*const u32, u32, MatcherBaseValuePolicy<*const u32, EqMatcher<u32>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u32, u32> = MatcherBase::<*const u32, u32>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const [u32; 4], [u32; 4]> as GetVTable<*const [u32; 4], [u32; 4], MatcherBaseValuePolicyPtrU32Array>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const [u32; 4], [u32; 4]> = MatcherBase::<*const [u32; 4], [u32; 4]>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const usize, usize> as GetVTable<*const usize, usize, MatcherBaseValuePolicy<*const usize, EqMatcher<u32>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const usize, usize> = MatcherBase::<*const usize, usize>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const u16, u16> as GetVTable<*const u16, u16, MatcherBaseValuePolicy<*const u16, EqMatcher<u16>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u16, u16> = MatcherBase::<*const u16, u16>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const Local<Value>, Local<Value>> as GetVTable<*const Local<Value>, Local<Value>, MatcherBaseValuePolicyPtrValue>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const Local<Value>, Local<Value>> = MatcherBase::<*const Local<Value>, Local<Value>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const SourceLocation, SourceLocation> as GetVTable<*const SourceLocation, SourceLocation, MatcherBaseValuePolicy<*const SourceLocation, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const SourceLocation, SourceLocation> = MatcherBase::<*const SourceLocation, SourceLocation>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const ConstVector<i32>, ConstVector<i32>> as GetVTable<*const ConstVector<i32>, ConstVector<i32>, MatcherBaseValuePolicyPtrI32Vector_2>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const ConstVector<i32>, ConstVector<i32>> = MatcherBase::<*const ConstVector<i32>, ConstVector<i32>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const Vector<i32>, Vector<i32>> as GetVTable<*const Vector<i32>, Vector<i32>, MatcherBaseValuePolicyPtrI32Vector_3>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const Vector<i32>, Vector<i32>> = MatcherBase::<*const Vector<i32>, Vector<i32>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TNode<Context>, TNode<Context>> as GetVTable<*const TNode<Context>, TNode<Context>, MatcherBaseValuePolicyPtrContext>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<Context>, TNode<Context>> = MatcherBase::<*const TNode<Context>, TNode<Context>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TNode<Int32T>, TNode<Int32T>> as GetVTable<*const TNode<Int32T>, TNode<Int32T>, MatcherBaseValuePolicyPtrInt32T>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<Int32T>, TNode<Int32T>> = MatcherBase::<*const TNode<Int32T>, TNode<Int32T>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TNode<IntPtrT>, TNode<IntPtrT>> as GetVTable<*const TNode<IntPtrT>, TNode<IntPtrT>, MatcherBaseValuePolicyPtrIntPtrT>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<IntPtrT>, TNode<IntPtrT>> = MatcherBase::<*const TNode<IntPtrT>, TNode<IntPtrT>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TNode<objects::Object>, TNode<objects::Object>> as GetVTable<*const TNode<objects::Object>, TNode<objects::Object>, MatcherBaseValuePolicyPtrObject>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<objects::Object>, TNode<objects::Object>> = MatcherBase::<*const TNode<objects::Object>, TNode<objects::Object>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TNode<Smi>, TNode<Smi>> as GetVTable<*const TNode<Smi>, TNode<Smi>, MatcherBaseValuePolicyPtrSmi>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<Smi>, TNode<Smi>> = MatcherBase::<*const TNode<Smi>, TNode<Smi>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TNode<Uint32T>, TNode<Uint32T>> as GetVTable<*const TNode<Uint32T>, TNode<Uint32T>, MatcherBaseValuePolicyPtrUint32T>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<Uint32T>, TNode<Uint32T>> = MatcherBase::<*const TNode<Uint32T>, TNode<Uint32T>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const TNode<UintPtrT>, TNode<UintPtrT>> as GetVTable<*const TNode<UintPtrT>, TNode<UintPtrT>, MatcherBaseValuePolicyPtrUintPtrT>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TNode<UintPtrT>, TNode<UintPtrT>> = MatcherBase::<*const TNode<UintPtrT>, TNode<UintPtrT>>::get_v_table);

impl<P: Copy> GetVTable<*const TryAbortResult, TryAbortResult, P> for MatcherBase<*const TryAbortResult, TryAbortResult>
where
    *const TryAbortResult: VTable_7<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TryAbortResult, TryAbortResult> {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::get_v_table::<P>(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const BasicBlockVector, BasicBlockVector> as GetVTable<*const BasicBlockVector, BasicBlockVector, MatcherBaseValuePolicyPtr<*const BasicBlockVector, *const MatcherInterface<*const BasicBlockVector>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const BasicBlockVector, BasicBlockVector> = MatcherBase::<*const BasicBlockVector, BasicBlockVector>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const NodeVector, NodeVector> as GetVTable<*const NodeVector, NodeVector, MatcherBaseValuePolicyPtr<*const NodeVector, *const MatcherInterface<*const NodeVector>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeVector, NodeVector> = MatcherBase::<*const NodeVector, NodeVector>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const BasicBlock, BasicBlock> as GetVTable<*const BasicBlock, BasicBlock, MatcherBaseValuePolicyPtr<*const BasicBlock, *const MatcherInterface<*const BasicBlock>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const BasicBlock, BasicBlock> = MatcherBase::<*const BasicBlock, BasicBlock>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const CallDescriptor> as GetVTable<*const CallDescriptor, *const CallDescriptor, MatcherBaseValuePolicy<*const CallDescriptor, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const CallDescriptor> = <MatcherBase<*const CallDescriptor>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const NodeInputs, NodeInputs> as GetVTable<*const NodeInputs, NodeInputs, MatcherBaseValuePolicyPtr<*const NodeInputs, *const MatcherInterface<*const NodeInputs>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeInputs, NodeInputs> = MatcherBase::<*const NodeInputs, NodeInputs>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const NodeUses, NodeUses> as GetVTable<*const NodeUses, NodeUses, MatcherBaseValuePolicyPtr<*const NodeUses, *const MatcherInterface<*const NodeUses>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeUses, NodeUses> = MatcherBase::<*const NodeUses, NodeUses>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseU32 as GetVTable<*const BitMask<u32, 16>, BitMask<u32, 16>, MatcherBaseValuePolicyPtrU32BitMask>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableU32 = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseUsize as GetVTable<*const BitMask<usize, 8, 3>, BitMask<usize, 8, 3>, MatcherBaseValuePolicyPtrUsize>: get_v_table(this: *mut Self) -> *const MatcherBaseVTableUsize = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const Status, Status> as GetVTable<*const Status, Status, MatcherBaseValuePolicyPtr<*const Status, *const MatcherInterface<*const Status>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const Status, Status> = MatcherBase::<*const Status, Status>::get_v_table);

impl<P: Copy> GetVTable<GCConfig, GCConfig, P> for MatcherBase<GCConfig>
where
    GCConfig: VTable_9<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<GCConfig> {
        <MatcherBase<GCConfig>>::get_v_table::<P>(this)
    }
}

impl<P: Copy> GetVTable<f64, f64, P> for MatcherBase<f64>
where
    f64: VTable_3<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<f64> {
        <MatcherBase<f64>>::get_v_table::<P>(this)
    }
}

impl<P: Copy> GetVTable<f32, f32, P> for MatcherBase<f32>
where
    f32: VTable_8<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<f32> {
        <MatcherBase<f32>>::get_v_table::<P>(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<i32> as GetVTable<i32, i32, MatcherBaseValuePolicy<i32, EqMatcher<i32>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<i32> = <MatcherBase<i32>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<isize> as GetVTable<isize, isize, MatcherBaseValuePolicy<isize, EqMatcher<isize>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<isize> = <MatcherBase<isize>>::get_v_table);
rt::forward!(MatcherBase<string> as GetVTable<string, string, MatcherBaseValuePolicyEqMatcher<string, EqMatcher<string>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<string> = <MatcherBase<string>>::get_v_table);
rt::forward!(MatcherBase<string_view> as GetVTable<string_view, string_view, MatcherBaseValuePolicyEqMatcher<string_view, EqMatcher<string>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<string_view> = <MatcherBase<string_view>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<unique_ptr<Task, default_delete<Task>>> as GetVTable<unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>, MatcherBaseValuePolicyTask>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<unique_ptr<Task, default_delete<Task>>> = <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<u32> as GetVTable<u32, u32, MatcherBaseValuePolicy<u32, EqMatcher<u32>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<u32> = <MatcherBase<u32>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<usize> as GetVTable<usize, usize, MatcherBaseValuePolicy<usize, EqMatcher<usize>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<usize> = <MatcherBase<usize>>::get_v_table);

impl<T: Copy> GetVTable<*mut Isolate, *mut Isolate, MatcherBaseValuePolicy<*mut Isolate, T>>
    for MatcherBase<*mut Isolate>
where
    *mut Isolate: VTable_5<MatcherBaseValuePolicy<*mut Isolate, T>>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*mut Isolate> {
        <MatcherBase<*mut Isolate>>::get_v_table::<T>(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Local<Object>> as GetVTable<Local<Object>, Local<Object>, MatcherBaseValuePolicy<Local<Object>, AnythingMatcher>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Local<Object>> = <MatcherBase<Local<Object>>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Local<SharedArrayBuffer>> as GetVTable<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>, MatcherBaseValuePolicySharedArrayBuffer>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Local<SharedArrayBuffer>> = <MatcherBase<Local<SharedArrayBuffer>>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<ExternalReference> as GetVTable<ExternalReference, ExternalReference, MatcherBaseValuePolicy<ExternalReference, EqMatcher<ExternalReference>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<ExternalReference> = <MatcherBase<ExternalReference>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Handle<HeapObject>> as GetVTable<Handle<HeapObject>, Handle<HeapObject>, MatcherBaseValuePolicyHeapObject>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Handle<HeapObject>> = <MatcherBase<Handle<HeapObject>>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<MachineRepresentation> as GetVTable<MachineRepresentation, MachineRepresentation, MatcherBaseValuePolicy<MachineRepresentation, EqMatcher<MachineRepresentation>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<MachineRepresentation> = <MatcherBase<MachineRepresentation>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<MachineType> as GetVTable<MachineType, MachineType, MatcherBaseValuePolicy<MachineType, EqMatcher<MachineType>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<MachineType> = <MatcherBase<MachineType>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<*const *mut BasicBlock, *mut BasicBlock> as GetVTable<*const *mut BasicBlock, *mut BasicBlock, MatcherBaseValuePolicy<*const *mut BasicBlock, EqMatcher<*mut BasicBlock>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock> = MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<FieldAccess> as GetVTable<FieldAccess, FieldAccess, MatcherBaseValuePolicyEqMatcher<FieldAccess, EqMatcher<FieldAccess>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<FieldAccess> = <MatcherBase<FieldAccess>>::get_v_table);

impl<P: Copy> GetVTable<*mut Node, *mut Node, P> for MatcherBase<*mut Node>
where
    *mut Node: VTable<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*mut Node> {
        <MatcherBase<*mut Node>>::get_v_table::<P>(this)
    }
}

impl<P: Copy> GetVTable<*const *mut Node, *mut Node, P> for MatcherBase<*const *mut Node, *mut Node>
where
    *const *mut Node: VTable_2<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut Node, *mut Node> {
        MatcherBase::<*const *mut Node, *mut Node>::get_v_table::<P>(this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<NumberOperationHint> as GetVTable<NumberOperationHint, NumberOperationHint, MatcherBaseValuePolicy<NumberOperationHint, EqMatcher<NumberOperationHint>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<NumberOperationHint> = <MatcherBase<NumberOperationHint>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<StoreRepresentation> as GetVTable<StoreRepresentation, StoreRepresentation, MatcherBaseValuePolicy<StoreRepresentation, EqMatcher<StoreRepresentation>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<StoreRepresentation> = <MatcherBase<StoreRepresentation>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Status> as GetVTable<Status, Status, MatcherBaseValuePolicyPtr<Status, *const MatcherInterface<Status>>>: get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Status> = <MatcherBase<Status>>::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(GCConfig as VTable_9<MatcherBaseValuePolicy<GCConfig, AnythingMatcher>>: value() -> &'static rt::Const<MatcherBaseVTable<GCConfig>> = &V_TABLE_ANYTHING_MATCHER_GC_CONFIG);
#[cfg(feature = "unittests")]
rt::forward!(GCConfig as VTable_9<MatcherBaseValuePolicyPtr<GCConfig, *const MatcherInterface<*const GCConfig>>>: value() -> &'static rt::Const<MatcherBaseVTable<GCConfig>> = &V_TABLE_GC_CONFIG);
#[cfg(feature = "unittests")]
rt::forward!(f64 as VTable_3<MatcherBaseValuePolicy<f64, EqMatcher<f64>>>: value() -> &'static rt::Const<MatcherBaseVTable<f64>> = &V_TABLE_F64_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(f64 as VTable_3<MatcherBaseValuePolicyPtr<f64, *const MatcherInterface<*const f64>>>: value() -> &'static rt::Const<MatcherBaseVTable<f64>> = &V_TABLE_F64_MATCHER_INTERFACE_2);
#[cfg(feature = "unittests")]
rt::forward!(f64 as VTable_3<MatcherBaseValuePolicyPtr<f64, *const MatcherInterface<f64>>>: value() -> &'static rt::Const<MatcherBaseVTable<f64>> = &V_TABLE_F64_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(*const TryAbortResult as VTable_7<MatcherBaseValuePolicy<*const TryAbortResult, EqMatcher<TryAbortResult>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>> = &V_TABLE_TRY_ABORT_RESULT_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(*const TryAbortResult as VTable_7<MatcherBaseValuePolicyPtr<*const TryAbortResult, *const MatcherInterface<*const TryAbortResult>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>> = &V_TABLE_TRY_ABORT_RESULT_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(*mut Isolate as VTable_5<MatcherBaseValuePolicy<*mut Isolate, AnythingMatcher>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Isolate>> = &V_TABLE_ANYTHING_MATCHER_ISOLATE);
#[cfg(feature = "unittests")]
rt::forward!(*mut Isolate as VTable_5<MatcherBaseValuePolicy<*mut Isolate, EqMatcher<*mut Isolate>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Isolate>> = &V_TABLE_ISOLATE);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicyPtr<*mut Node, *const MatcherInterface<*mut Node>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_NODE_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Context>>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_CONTEXT_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Uint32T>>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_UINT32_T_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicy<*mut Node, AnythingMatcher>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_ANYTHING_MATCHER_NODE);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Word32T>>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_WORD32_T);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<IntPtrT>>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_INT_PTR_T_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicy<*mut Node, EqMatcher<*mut Node>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_NODE_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicyPtr<*mut Node, *const MatcherInterface<*const *mut Node>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_NODE_MATCHER_INTERFACE_2);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<objects::Object>>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_OBJECT_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(*mut Node as VTable<MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<HeapObject>>>>: value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> = &V_TABLE_HEAP_OBJECT_T_NODE);
#[cfg(feature = "unittests")]
rt::forward!(*const i32 as VTable_10<MatcherBaseValuePolicy<*const i32, EqMatcher<i32>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const i32, i32>> = &V_TABLE_I32_EQ_MATCHER_2);
#[cfg(feature = "unittests")]
rt::forward!(*const i32 as VTable_10<MatcherBaseValuePolicyPtr<*const i32, *const MatcherInterface<*const i32>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const i32, i32>> = &V_TABLE_I32_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(*const string as VTable_4<MatcherBaseValuePolicyPtr<*const string, *const MatcherInterface<*const string>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const string, string>> = &V_TABLE_STRING_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(*const string as VTable_4<MatcherBaseValuePolicy<*const string, EqMatcher<*const i8>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const string, string>> = &V_TABLE_STR);
rt::forward!(*const string as VTable_4<MatcherBaseValuePolicyEqMatcher<*const string, EqMatcher<string>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const string, string>> = &V_TABLE_STRING);
#[cfg(feature = "unittests")]
rt::forward!(*const *mut Node as VTable_2<MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut rt::c_void>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> = &V_TABLE_MUTRTCVOID);
#[cfg(feature = "unittests")]
rt::forward!(*const *mut Node as VTable_2<MatcherBaseValuePolicyPtr<*const *mut Node, *const MatcherInterface<*const *mut Node>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> = &V_TABLE_NODE_MATCHER_INTERFACE_3);
#[cfg(feature = "unittests")]
rt::forward!(*const *mut Node as VTable_2<MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut Node>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> = &V_TABLE_NODE_EQ_MATCHER_2);
#[cfg(feature = "unittests")]
rt::forward!(f32 as VTable_8<MatcherBaseValuePolicy<f32, EqMatcher<f32>>>: value() -> &'static rt::Const<MatcherBaseVTable<f32>> = &V_TABLE_F32_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(f32 as VTable_8<MatcherBaseValuePolicyPtr<f32, *const MatcherInterface<*const f32>>>: value() -> &'static rt::Const<MatcherBaseVTable<f32>> = &V_TABLE_F32_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(*const f64 as VTable_6<MatcherBaseValuePolicyPtr<*const f64, *const MatcherInterface<*const f64>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const f64, f64>> = &V_TABLE_F64_MATCHER_INTERFACE_3);
#[cfg(feature = "unittests")]
rt::forward!(*const f64 as VTable_6<MatcherBaseValuePolicy<*const f64, EqMatcher<f64>>>: value() -> &'static rt::Const<MatcherBaseVTable<*const f64, f64>> = &V_TABLE_F64_EQ_MATCHER_2);

#[cfg(feature = "unittests")]
pub type MatcherBaseBufferIdleTask =
    MatcherBaseBuffer<*const TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseBufferTask = MatcherBaseBuffer<*const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>;

pub type MatcherBaseBufferNode = MatcherBaseBuffer<*const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>;

pub type MatcherBaseValuePolicyUseCounterFeature =
    MatcherBaseValuePolicy<*const pair<UseCounterFeature, i32>, EqMatcher<pair<UseCounterFeature, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseValuePolicyTaskTuple =
    MatcherBaseValuePolicy<*const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, AnythingMatcher>;

pub type MatcherBaseValuePolicyNode =
    MatcherBaseValuePolicy<*const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, AnythingMatcher>;

pub type MatcherBaseValuePolicyTask = MatcherBaseValuePolicy<unique_ptr<Task, default_delete<Task>>, AnythingMatcher>;

pub type MatcherBaseValuePolicySharedArrayBuffer =
    MatcherBaseValuePolicy<Local<SharedArrayBuffer>, EqMatcher<Local<SharedArrayBuffer>>>;

pub type MatcherBaseValuePolicyHeapObject = MatcherBaseValuePolicy<Handle<HeapObject>, EqMatcher<Handle<HeapObject>>>;

impl<T: Copy, U: Copy, M: Copy> Get<T, U, M> for MatcherBaseValuePolicy<T, M> {
    #[inline(always)]
    unsafe fn get(m: *const MatcherBase<T, U>) -> *const M { MatcherBaseValuePolicy::<T, M>::get::<U>(m) }
}

impl<T: Copy, V: Copy, U: Copy> InitMatcherBase<T, V, EqMatcher<U>> for MatcherBaseValuePolicy<T, EqMatcher<U>> {
    #[inline(always)]
    unsafe fn init(m: *mut MatcherBase<T, V>, impl_: EqMatcher<U>) {
        MatcherBaseValuePolicy::<T, EqMatcher<U>>::init::<V>(m, impl_)
    }
}

impl<T: Copy, U: Copy> InitMatcherBase<T, U, AnythingMatcher> for MatcherBaseValuePolicy<T, AnythingMatcher> {
    #[inline(always)]
    unsafe fn init(m: *mut MatcherBase<T, U>, impl_: AnythingMatcher) {
        MatcherBaseValuePolicy::<T, AnythingMatcher>::init::<U>(m, impl_)
    }
}

impl<T: Copy, V: Copy, U: Copy> Get<T, V, EqMatcher<U>> for MatcherBaseValuePolicyEqMatcher<T, EqMatcher<U>> {
    #[inline(always)]
    unsafe fn get(m: *const MatcherBase<T, V>) -> *const EqMatcher<U> {
        MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<U>>::get::<V>(m)
    }
}

pub trait NewWithV<T>: Sized {
    unsafe fn new(v: T) -> Self;
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> InitString<T, U, V, W>
    for MatcherBaseValuePolicyEqMatcher<T, EqMatcher<string>>
where
    SharedPayload<EqMatcher<string>>: NewWithV<V>,
{
    #[inline(always)]
    unsafe fn init(m: *mut MatcherBase<T, U>, arg: V) {
        MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<string>>::init::<U, V>(m, arg)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseValuePolicyEqMatcher<FieldAccess, EqMatcher<FieldAccess>> as InitString<FieldAccess, FieldAccess, *mut EqMatcher<FieldAccess>, EqMatcher<FieldAccess>>: init(m: *mut MatcherBase<FieldAccess>, arg: *mut EqMatcher<FieldAccess>) = MatcherBaseValuePolicyEqMatcher::<FieldAccess, EqMatcher<FieldAccess>>::init);

pub type MatcherBaseValuePolicyPtrI32Span =
    MatcherBaseValuePolicyPtr<*const span<i32, *const i32>, *const MatcherInterface<*const span<i32, *const i32>>>;

pub type MatcherBaseValuePolicyPtrI32Span_2 =
    MatcherBaseValuePolicyPtr<*const span<i32>, *const MatcherInterface<*const span<i32>>>;

pub type MatcherBaseValuePolicyPtrTask = MatcherBaseValuePolicyPtr<
    *const unique_ptr<Task, default_delete<Task>>,
    *const MatcherInterface<*const unique_ptr<Task, default_delete<Task>>>,
>;

pub type MatcherBaseValuePolicyPtrI32Vector = MatcherBaseValuePolicyPtr<
    *const vector<i32, allocator<i32>>,
    *const MatcherInterface<*const vector<i32, allocator<i32>>>,
>;

pub type MatcherBaseValuePolicyPtrString = MatcherBaseValuePolicyPtr<
    *const vector<string, allocator<string>>,
    *const MatcherInterface<*const vector<string, allocator<string>>>,
>;

pub type MatcherBaseValuePolicyPtrU8 = MatcherBaseValuePolicyPtr<
    *const vector<u8, allocator<u8>>,
    *const MatcherInterface<*const vector<u8, allocator<u8>>>,
>;

pub type MatcherBaseValuePolicyPtrU16 = MatcherBaseValuePolicyPtr<
    *const vector<u16, allocator<u16>>,
    *const MatcherInterface<*const vector<u16, allocator<u16>>>,
>;

pub type MatcherBaseValuePolicyPtrU32Array =
    MatcherBaseValuePolicyPtr<*const [u32; 4], *const MatcherInterface<*const [u32; 4]>>;

pub type MatcherBaseValuePolicyPtrValue =
    MatcherBaseValuePolicyPtr<*const Local<Value>, *const MatcherInterface<*const Local<Value>>>;

pub type MatcherBaseValuePolicyPtrI32Vector_2 =
    MatcherBaseValuePolicyPtr<*const ConstVector<i32>, *const MatcherInterface<*const ConstVector<i32>>>;

pub type MatcherBaseValuePolicyPtrI32Vector_3 =
    MatcherBaseValuePolicyPtr<*const Vector<i32>, *const MatcherInterface<*const Vector<i32>>>;

pub type MatcherBaseValuePolicyPtrContext =
    MatcherBaseValuePolicyPtr<*const TNode<Context>, *const MatcherInterface<*const TNode<Context>>>;

pub type MatcherBaseValuePolicyPtrInt32T =
    MatcherBaseValuePolicyPtr<*const TNode<Int32T>, *const MatcherInterface<*const TNode<Int32T>>>;

pub type MatcherBaseValuePolicyPtrIntPtrT =
    MatcherBaseValuePolicyPtr<*const TNode<IntPtrT>, *const MatcherInterface<*const TNode<IntPtrT>>>;

pub type MatcherBaseValuePolicyPtrObject =
    MatcherBaseValuePolicyPtr<*const TNode<objects::Object>, *const MatcherInterface<*const TNode<objects::Object>>>;

pub type MatcherBaseValuePolicyPtrSmi =
    MatcherBaseValuePolicyPtr<*const TNode<Smi>, *const MatcherInterface<*const TNode<Smi>>>;

pub type MatcherBaseValuePolicyPtrUint32T =
    MatcherBaseValuePolicyPtr<*const TNode<Uint32T>, *const MatcherInterface<*const TNode<Uint32T>>>;

pub type MatcherBaseValuePolicyPtrUintPtrT =
    MatcherBaseValuePolicyPtr<*const TNode<UintPtrT>, *const MatcherInterface<*const TNode<UintPtrT>>>;

pub type MatcherBaseValuePolicyPtrU32BitMask =
    MatcherBaseValuePolicyPtr<*const BitMask<u32, 16>, *const MatcherInterface<*const BitMask<u32, 16>>>;

pub type MatcherBaseValuePolicyPtrUsize =
    MatcherBaseValuePolicyPtr<*const BitMask<usize, 8, 3>, *const MatcherInterface<*const BitMask<usize, 8, 3>>>;

#[cfg(feature = "unittests")]
impl<T: Copy, V: Copy, U: Copy> Get<T, V, MatcherInterface<U>>
    for MatcherBaseValuePolicyPtr<T, *const MatcherInterface<U>>
{
    #[inline(always)]
    unsafe fn get(m: *const MatcherBase<T, V>) -> *const MatcherInterface<U> {
        MatcherBaseValuePolicyPtr::<T, *const MatcherInterface<U>>::get::<V>(m)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, V: Copy, U: Copy> InitMatcherBase<T, V, *const MatcherInterface<U>>
    for MatcherBaseValuePolicyPtr<T, *const MatcherInterface<U>>
where
    UniquePtrDefaultDelete<MatcherInterface<U>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn init(m: *mut MatcherBase<T, V>, impl_: *const MatcherInterface<U>) {
        MatcherBaseValuePolicyPtr::<T, *const MatcherInterface<U>>::init::<V>(m, impl_)
    }
}

pub trait GetVTable<T, U, P>: Sized {
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<T, U>;
}

pub trait InitMatcherBase<T, U, M>: Sized {
    unsafe fn init(m: *mut MatcherBase<T, U>, impl_: M);
}

pub trait InitString<T, U, V, Arg>: Sized {
    unsafe fn init(m: *mut MatcherBase<T, U>, arg: V);
}

impl<V: Copy, T: Copy, T_2: Copy, U: Copy, W: Copy> Init<*mut V, T, W> for MatcherBase<T_2, U>
where
    Self: GetVTable<T_2, U, W>,
    W: InitMatcherBase<T_2, U, V>,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, m: *mut V) { MatcherBase::<T_2, U>::init::<V, W>(this, m) }
}

impl<V: Copy, T: Copy, U: Copy> Init<*const V, *const V, ()> for MatcherBase<T, U>
where
    Self: GetVTable<T, U, MatcherBaseValuePolicy<T, V>>,
    MatcherBaseValuePolicy<T, V>: InitMatcherBase<T, U, V>,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, m: *const V) { MatcherBase::<T, U>::init_2::<V>(this, m) }
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

/// A Matcher<T> is a copyable and IMMUTABLE (except by assignment)
/// object that can check whether a value of type T matches.  The
/// implementation of Matcher<T> is just a std::shared_ptr to const
/// MatcherInterface<T>.  Don't inherit from Matcher!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher<A0, T = A0> {
    pub base: MatcherBase<A0, T>,
    pub _of: std::marker::PhantomData<A0>,
}

impl<A0: Copy, T: Copy> Matcher<A0, T> {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        MatcherBase::<A0, T>::assign_move(this as *mut MatcherBase<A0, T>, other as *mut MatcherBase<A0, T>);
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const MatcherVtable<A0, T>)).destroy)(this) }
}

pub type MatcherUseCounterFeature = Matcher<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherI32Span = Matcher<*const span<i32, *const i32>, span<i32, *const i32>>;

impl<T: Copy> Matcher<*const T, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        MatcherBase<*const T, T>: Destroy_2,
    {
        <MatcherBase<*const T, T> as Destroy_2>::destroy(this as *mut MatcherBase<*const T, T>);
    }
}

#[cfg(feature = "unittests")]
pub type MatcherIdleTask = Matcher<
    *const TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
    TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherTaskTuple = Matcher<
    *const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherIsolate = Matcher<*const TupleIsolateLocal<Local<Object>>, TupleIsolateLocal<Local<Object>>>;

#[cfg(feature = "unittests")]
pub type MatcherIsolate_2 =
    Matcher<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>;

pub type MatcherNode = Matcher<*const tuple<*mut Node, *mut Node, u32>, tuple<*mut Node, *mut Node, u32>>;

pub type MatcherNode_2 = Matcher<
    *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

pub type MatcherNode_3 = Matcher<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherTask = Matcher<*const unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>>;

pub type MatcherI32Vector = Matcher<*const vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

pub type MatcherStringVector = Matcher<*const vector<string, allocator<string>>, vector<string, allocator<string>>>;

pub type MatcherU8 = Matcher<*const vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

pub type MatcherU16 = Matcher<*const vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

pub type MatcherU32 = Matcher<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub type MatcherUsize = Matcher<*const BitMask<usize, 8, 3>, BitMask<usize, 8, 3>>;

#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const i32, i32> as NewWithZone<*const Matcher<*const i32, i32>, (), false, (), (), false>: new(other: *const Self) -> Self = Matcher::<*const i32, i32>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const i32, i32> as NewWithZone<*mut Matcher<*const i32, i32>, (), false, (), (), false>: new(other: *mut Self) -> Self = Matcher::<*const i32, i32>::new_move);

impl<A0: Copy, T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for Matcher<A0, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Matcher::<A0, T>::dyn_destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherUseCounterFeature as NewWithZone<*mut MatcherUseCounterFeature, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TupleEmbedderStackState, TupleEmbedderStackState> as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(MatcherIdleTask as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Self::destroy);

impl<T: Copy, U: Copy, V: Copy> gmock_spec_builders::Destroy_2 for Matcher<*const tuple<T, U, V>, tuple<T, U, V>>
where
    MatcherBase<*const tuple<T, U, V>, tuple<T, U, V>>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Matcher::<*const tuple<T, U, V>, tuple<T, U, V>>::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TupleFnFunctionRef, TupleFnFunctionRef> as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TupleGCConfig, TupleGCConfig> as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Matcher::<*const TupleGCConfig, TupleGCConfig>::destroy_gc_config);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TupleF64, TupleF64> as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Matcher::<*const TupleF64, TupleF64>::destroy_f64_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherTaskTuple as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Self::destroy_task_tuple);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const tuple_1_4, tuple_1_4> as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Matcher::<*const tuple_1_4, tuple_1_4>::destroy_usize_tuple);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TupleIsolateU32, TupleIsolateU32> as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Matcher::<*const TupleIsolateU32, TupleIsolateU32>::destroy_isolate);
#[cfg(feature = "unittests")]
rt::forward!(MatcherIsolate as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Self::destroy_isolate);
#[cfg(feature = "unittests")]
rt::forward!(MatcherIsolate_2 as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Self::destroy_isolate);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> as gmock_spec_builders::Destroy_2: destroy(this: *mut Self) = Matcher::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::destroy_isolate);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const u8, u8> as NewWithZone<*const Matcher<*const u8, u8>, (), false, (), (), false>: new(other: *const Self) -> Self = Matcher::<*const u8, u8>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const u8, u8> as NewWithZone<*mut Matcher<*const u8, u8>, (), false, (), (), false>: new(other: *mut Self) -> Self = Matcher::<*const u8, u8>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const u32, u32> as NewWithZone<*const Matcher<*const u32, u32>, (), false, (), (), false>: new(other: *const Self) -> Self = Matcher::<*const u32, u32>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const u32, u32> as NewWithZone<*mut Matcher<*const u32, u32>, (), false, (), (), false>: new(other: *mut Self) -> Self = Matcher::<*const u32, u32>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const u16, u16> as NewWithZone<*mut Matcher<*const u16, u16>, (), false, (), (), false>: new(other: *mut Self) -> Self = Matcher::<*const u16, u16>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const SourceLocation, SourceLocation> as NewWithZone<*const Matcher<*const SourceLocation, SourceLocation>, (), false, (), (), false>: new(other: *const Self) -> Self = Matcher::<*const SourceLocation, SourceLocation>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const SourceLocation, SourceLocation> as NewWithZone<*mut Matcher<*const SourceLocation, SourceLocation>, (), false, (), (), false>: new(other: *mut Self) -> Self = Matcher::<*const SourceLocation, SourceLocation>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TryAbortResult, TryAbortResult> as NewWithZone<*mut Matcher<*const TryAbortResult, TryAbortResult>, (), false, (), (), false>: new(other: *mut Self) -> Self = Matcher::<*const TryAbortResult, TryAbortResult>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<EmbedderStackState> as NewWithZone<*const Matcher<EmbedderStackState>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<EmbedderStackState>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<GCConfig> as NewWithZone<*const Matcher<GCConfig>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<GCConfig>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<GCConfig> as NewWithZone<*mut Matcher<GCConfig>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<GCConfig>>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<f64> as NewWithZone<*const Matcher<f64>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<f64>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<f64> as NewWithZone<*mut Matcher<f64>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<f64>>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>> as NewWithZone<*const Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<unique_ptr<Task, default_delete<Task>>> as NewWithZone<*const Matcher<unique_ptr<Task, default_delete<Task>>>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<unique_ptr<Task, default_delete<Task>>>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<unique_ptr<Task, default_delete<Task>>> as NewWithZone<*mut Matcher<unique_ptr<Task, default_delete<Task>>>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<unique_ptr<Task, default_delete<Task>>>>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<u32> as NewWithZone<*const Matcher<u32>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<u32>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<u32> as NewWithZone<*mut Matcher<u32>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<u32>>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<usize> as NewWithZone<*const Matcher<usize>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<usize>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<usize> as NewWithZone<*mut Matcher<usize>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<usize>>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*mut Isolate> as NewWithZone<*const Matcher<*mut Isolate>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<*mut Isolate>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*mut Isolate> as NewWithZone<*mut Matcher<*mut Isolate>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<*mut Isolate>>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Local<Object>> as NewWithZone<*const Matcher<Local<Object>>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<Local<Object>>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Local<Object>> as NewWithZone<*mut Matcher<Local<Object>>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<Local<Object>>>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Local<SharedArrayBuffer>> as NewWithZone<*const Matcher<Local<SharedArrayBuffer>>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<Local<SharedArrayBuffer>>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Local<SharedArrayBuffer>> as NewWithZone<*mut Matcher<Local<SharedArrayBuffer>>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<Local<SharedArrayBuffer>>>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<FunctionRef<unsafe fn(usize) -> bool>> as NewWithZone<*const Matcher<FunctionRef<unsafe fn(usize) -> bool>>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<FunctionRef<unsafe fn(usize) -> bool>>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const *mut BasicBlock, *mut BasicBlock> as NewWithZone<*const Matcher<*const *mut BasicBlock, *mut BasicBlock>, (), false, (), (), false>: new(other: *const Self) -> Self = Matcher::<*const *mut BasicBlock, *mut BasicBlock>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const *mut BasicBlock, *mut BasicBlock> as NewWithZone<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>, (), false, (), (), false>: new(other: *mut Self) -> Self = Matcher::<*const *mut BasicBlock, *mut BasicBlock>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*mut Node> as NewWithZone<*const Matcher<*mut Node>, (), false, (), (), false>: new(other: *const Self) -> Self = <Matcher<*mut Node>>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*mut Node> as NewWithZone<*mut Matcher<*mut Node>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<*mut Node>>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const *mut Node, *mut Node> as NewWithZone<*const Matcher<*const *mut Node, *mut Node>, (), false, (), (), false>: new(other: *const Self) -> Self = Matcher::<*const *mut Node, *mut Node>::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const *mut Node, *mut Node> as NewWithZone<*mut Matcher<*const *mut Node, *mut Node>, (), false, (), (), false>: new(other: *mut Self) -> Self = Matcher::<*const *mut Node, *mut Node>::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Status> as NewWithZone<*mut Matcher<Status>, (), false, (), (), false>: new(other: *mut Self) -> Self = <Matcher<Status>>::new_move);

impl Matcher<*mut Isolate> {
    /// NOLINT
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy, U: Copy>(this: *mut Self, m: T)
    where
        MatcherBase<*mut Isolate>: Init<T, M, U>,
    {
        <MatcherBase<*mut Isolate>>::construct_from_m::<T, M, U>(this as *mut MatcherBase<*mut Isolate>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_ISOLATE_VTABLE);
    }
}

impl Matcher<*mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy, U: Copy>(this: *mut Self, m: T)
    where
        MatcherBase<*mut Node>: Init<T, M, U>,
    {
        <MatcherBase<*mut Node>>::construct_from_m::<T, M, U>(this as *mut MatcherBase<*mut Node>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_VTABLE);
    }
}

impl Matcher<*const *mut Node, *mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy>(this: *mut Self, m: *mut EqMatcher<*mut T>)
    where
        *const *mut Node: VTable_2<MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut T>>>,
    {
        MatcherBase::<*const *mut Node, *mut Node>::construct_from_m::<T>(
            this as *mut MatcherBase<*const *mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_NODE_2_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherVtable<A0, T = A0> {
    pub destroy: unsafe fn(*mut Matcher<A0, T>),
    pub delete: unsafe fn(*mut Matcher<A0, T>),
    pub describe_to: unsafe fn(*const Matcher<A0, T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const Matcher<A0, T>, *mut ostream),
    pub _of: std::marker::PhantomData<A0>,
}

pub type MatcherVtableUseCounterFeature =
    MatcherVtable<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherVtableI32Span = MatcherVtable<*const span<i32, *const i32>, span<i32, *const i32>>;

#[cfg(feature = "unittests")]
pub type MatcherVtableTaskTuple = MatcherVtable<
    *const TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherVtableIsolate =
    MatcherVtable<*const TupleIsolateLocal<Local<Object>>, TupleIsolateLocal<Local<Object>>>;

#[cfg(feature = "unittests")]
pub type MatcherVtableIsolate_2 =
    MatcherVtable<*const TupleIsolateLocal<Local<SharedArrayBuffer>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>;

pub type MatcherVtableNode = MatcherVtable<
    *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
>;

pub type MatcherVtableNode_2 = MatcherVtable<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherVtableTask =
    MatcherVtable<*const unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>>;

pub type MatcherVtableI32Vector = MatcherVtable<*const vector<i32, allocator<i32>>, vector<i32, allocator<i32>>>;

pub type MatcherVtableString =
    MatcherVtable<*const vector<string, allocator<string>>, vector<string, allocator<string>>>;

pub type MatcherVtableU8 = MatcherVtable<*const vector<u8, allocator<u8>>, vector<u8, allocator<u8>>>;

pub type MatcherVtableU16 = MatcherVtable<*const vector<u16, allocator<u16>>, vector<u16, allocator<u16>>>;

pub type MatcherVtableU32 = MatcherVtable<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub type MatcherVtableUsize = MatcherVtable<*const BitMask<usize, 8, 3>, BitMask<usize, 8, 3>>;

#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const f64, f64> as ConstructWithImplF64<f64>: construct(this: *mut Self, impl_: *const MatcherInterface<*const f64>) = Matcher::<*const f64, f64>::construct_from_f64);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const Local<Value>, Local<Value>> as ConstructWithImplF64<Local<Value>>: construct(this: *mut Self, impl_: *const MatcherInterface<*const Local<Value>>) = Matcher::<*const Local<Value>, Local<Value>>::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TNode<Context>, TNode<Context>> as gmock_matchers::ConstructWithImpl<TNode<Context>>: construct(this: *mut Self, impl_: *const MatcherInterface<*const TNode<Context>>) = Matcher::<*const TNode<Context>, TNode<Context>>::construct_from_context);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TNode<Int32T>, TNode<Int32T>> as gmock_matchers::ConstructWithImpl<TNode<Int32T>>: construct(this: *mut Self, impl_: *const MatcherInterface<*const TNode<Int32T>>) = Matcher::<*const TNode<Int32T>, TNode<Int32T>>::construct_from_int32_t);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TNode<IntPtrT>, TNode<IntPtrT>> as gmock_matchers::ConstructWithImpl<TNode<IntPtrT>>: construct(this: *mut Self, impl_: *const MatcherInterface<*const TNode<IntPtrT>>) = Matcher::<*const TNode<IntPtrT>, TNode<IntPtrT>>::construct_from_int_ptr_t);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TNode<objects::Object>, TNode<objects::Object>> as gmock_matchers::ConstructWithImpl<TNode<objects::Object>>: construct(this: *mut Self, impl_: *const MatcherInterface<*const TNode<objects::Object>>) = Matcher::<*const TNode<objects::Object>, TNode<objects::Object>>::construct_from_object);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TNode<Smi>, TNode<Smi>> as gmock_matchers::ConstructWithImpl<TNode<Smi>>: construct(this: *mut Self, impl_: *const MatcherInterface<*const TNode<Smi>>) = Matcher::<*const TNode<Smi>, TNode<Smi>>::construct_from_smi);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TNode<Uint32T>, TNode<Uint32T>> as gmock_matchers::ConstructWithImpl<TNode<Uint32T>>: construct(this: *mut Self, impl_: *const MatcherInterface<*const TNode<Uint32T>>) = Matcher::<*const TNode<Uint32T>, TNode<Uint32T>>::construct_from_uint32_t);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TNode<UintPtrT>, TNode<UintPtrT>> as gmock_matchers::ConstructWithImpl<TNode<UintPtrT>>: construct(this: *mut Self, impl_: *const MatcherInterface<*const TNode<UintPtrT>>) = Matcher::<*const TNode<UintPtrT>, TNode<UintPtrT>>::construct_from_uint_ptr_t);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const Status, Status> as gmock_matchers::ConstructWithImpl<Status>: construct(this: *mut Self, impl_: *const MatcherInterface<*const Status>) = Matcher::<*const Status, Status>::construct_from_status);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<f64> as ConstructWithImplF64<f64>: construct(this: *mut Self, impl_: *const MatcherInterface<*const f64>) = <Matcher<f64>>::construct_from_f64);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<f32> as ConstructWithImplF64<f32>: construct(this: *mut Self, impl_: *const MatcherInterface<*const f32>) = <Matcher<f32>>::construct_from_f32);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const *mut Node, *mut Node> as gmock_matchers::ConstructWithImpl<*mut Node>: construct(this: *mut Self, impl_: *const MatcherInterface<*const *mut Node>) = Matcher::<*const *mut Node, *mut Node>::construct_from_node);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<f64> as ConstructWithImpl<f64>: construct(this: *mut Self, impl_: *const MatcherInterface<f64>) = <Matcher<f64>>::construct_from_as);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*mut Node> as ConstructWithImpl<*mut Node>: construct(this: *mut Self, impl_: *const MatcherInterface<*mut Node>) = <Matcher<*mut Node>>::construct_from_as);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Status> as ConstructWithImpl<Status>: construct(this: *mut Self, impl_: *const MatcherInterface<Status>) = <Matcher<Status>>::construct_from_as);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const tuple_0, tuple_0> as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Matcher::<*const tuple_0, tuple_0>::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TupleGCConfig, TupleGCConfig> as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Matcher::<*const TupleGCConfig, TupleGCConfig>::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TupleF64, TupleF64> as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Matcher::<*const TupleF64, TupleF64>::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(MatcherTaskTuple as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Self::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const tuple_1_4, tuple_1_4> as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Matcher::<*const tuple_1_4, tuple_1_4>::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TupleIsolateU32, TupleIsolateU32> as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Matcher::<*const TupleIsolateU32, TupleIsolateU32>::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(MatcherIsolate as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Self::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(MatcherIsolate_2 as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Self::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>> as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Matcher::<*const tuple_1_2<*mut Isolate>, tuple_1_2<*mut Isolate>>::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(MatcherNode_2 as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Self::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(MatcherNode_3 as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Self::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>> as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = Matcher::<*const tuple_1_2<*mut Node>, tuple_1_2<*mut Node>>::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const usize, usize> as ConstructStr<*const EqMatcher<u32>, *const EqMatcher<u32>>: construct(this: *mut Self, m: *const EqMatcher<u32>) = Matcher::<*const usize, usize>::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const TryAbortResult, TryAbortResult> as ConstructStr<*const EqMatcher<TryAbortResult>, *const EqMatcher<TryAbortResult>>: construct(this: *mut Self, m: *const EqMatcher<TryAbortResult>) = Matcher::<*const TryAbortResult, TryAbortResult>::construct_from_m);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<GCConfig> as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = <Matcher<GCConfig>>::construct_from_m);

#[cfg(feature = "unittests")]
impl<T: Copy, M: Copy, U: Copy> gmock_matchers::Construct<T, M, U> for Matcher<*mut Isolate>
where
    MatcherBase<*mut Isolate>: Init<T, M, U>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: T) { <Matcher<*mut Isolate>>::construct_from_m::<T, M, U>(this, m) }
}

#[cfg(feature = "unittests")]
rt::forward!(Matcher<Local<Object>> as gmock_matchers::Construct<*const AnythingMatcher, *const AnythingMatcher, ()>: construct(this: *mut Self, m: *const AnythingMatcher) = <Matcher<Local<Object>>>::construct_from_m);

/// The following two specializations allow the user to write str
/// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string
/// matcher is expected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherString {
    pub base: MatcherBase<*const string, string>,
}

impl MatcherString {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const string, string>::new_copy(other as *const MatcherBase<*const string, string>),
        };
        this.base.base.vptr = rt::table!(MATCHER_STRING_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const string, string>::new_move(other as *mut MatcherBase<*const string, string>),
        };
        this.base.base.vptr = rt::table!(MATCHER_STRING_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        MatcherBase::<*const string, string>::assign_move(
            this as *mut MatcherBase<*const string, string>,
            other as *mut MatcherBase<*const string, string>,
        );
        this
    }

    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) { ((**(this as *const *const MatcherStringVtable)).destroy)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherBase::<*const string, string>::destroy_string(this as *mut MatcherBase<*const string, string>);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherString as NewWithZone<*const MatcherString, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(MatcherString as NewWithZone<*mut MatcherString, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(MatcherString as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::dyn_destroy);

impl MatcherString {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterface<*const string>) {
        MatcherBase::<*const string, string>::construct(this as *mut MatcherBase<*const string, string>, impl_);
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VTABLE);
    }

    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy>(this: *mut Self, m: T)
    where
        MatcherBase<*const string, string>: Construct<T, M>,
    {
        <MatcherBase<*const string, string> as Construct<T, M>>::construct(
            this as *mut MatcherBase<*const string, string>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringVtable {
    pub destroy: unsafe fn(*mut MatcherString),
    pub delete: unsafe fn(*mut MatcherString),
    pub describe_to: unsafe fn(*const MatcherString, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherString, *mut ostream),
}

impl rt::Destroy for MatcherString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherString) { MatcherString::destroy(this) }
}

pub static MATCHER_STRING_VTABLE: rt::Const<(rt::VTable<MatcherStringVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherStringVtable {
        destroy: MatcherString::destroy,
        delete: |p0| unsafe {
            MatcherString::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            MatcherBase::<*const string, string>::describe_to(p0 as *const MatcherBase<*const string, string>, p1)
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBase::<*const string, string>::describe_negation_to(
                p0 as *const MatcherBase<*const string, string>,
                p1,
            )
        },
    },
},));

pub trait Construct<T, M>: Sized {
    unsafe fn construct(this: *mut MatcherBase<*const string, string>, m: T);
}

impl<T: Copy, M: Copy> ConstructStr<T, M> for MatcherString
where
    MatcherBase<*const string, string>: Construct<T, M>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: T) { MatcherString::construct_from_m::<T, M>(this, m) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringBasicString {
    pub base: MatcherBase<string>,
}

impl MatcherStringBasicString {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <MatcherBase<string>>::assign_move(this as *mut MatcherBase<string>, other as *mut MatcherBase<string>);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<string>>::destroy_string_basic_string(this as *mut MatcherBase<string>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut EqMatcher<string>) {
        <MatcherBase<string>>::construct_from_m(this as *mut MatcherBase<string>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_BASIC_STRING_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringBasicStringVtable {
    pub destroy: unsafe fn(*mut MatcherStringBasicString),
    pub delete: unsafe fn(*mut MatcherStringBasicString),
    pub describe_to: unsafe fn(*const MatcherStringBasicString, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherStringBasicString, *mut ostream),
}

impl rt::Destroy for MatcherStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherStringBasicString) { MatcherStringBasicString::destroy(this) }
}

pub static MATCHER_STRING_BASIC_STRING_VTABLE: rt::Const<(rt::VTable<MatcherStringBasicStringVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherStringBasicStringVtable {
            destroy: MatcherStringBasicString::destroy,
            delete: |p0| unsafe {
                MatcherStringBasicString::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe { <MatcherBase<string>>::describe_to(p0 as *const MatcherBase<string>, p1) },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<string>>::describe_negation_to(p0 as *const MatcherBase<string>, p1)
            },
        },
    },));

/// The following two specializations allow the user to write str
/// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string_view
/// matcher is expected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringView {
    pub base: MatcherBase<*const string_view, string_view>,
}

impl MatcherStringView {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        MatcherBase::<*const string_view, string_view>::assign_move(
            this as *mut MatcherBase<*const string_view, string_view>,
            other as *mut MatcherBase<*const string_view, string_view>,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherBase::<*const string_view, string_view>::destroy_string_view(
            this as *mut MatcherBase<*const string_view, string_view>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut EqMatcher<string>) {
        MatcherBase::<*const string_view, string_view>::construct_from_m(
            this as *mut MatcherBase<*const string_view, string_view>,
            m,
        );
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringViewVtable {
    pub destroy: unsafe fn(*mut MatcherStringView),
    pub delete: unsafe fn(*mut MatcherStringView),
    pub describe_to: unsafe fn(*const MatcherStringView, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherStringView, *mut ostream),
}

impl rt::Destroy for MatcherStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherStringView) { MatcherStringView::destroy(this) }
}

pub static MATCHER_STRING_VIEW_VTABLE: rt::Const<(rt::VTable<MatcherStringViewVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherStringViewVtable {
            destroy: MatcherStringView::destroy,
            delete: |p0| unsafe {
                MatcherStringView::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe {
                MatcherBase::<*const string_view, string_view>::describe_to(
                    p0 as *const MatcherBase<*const string_view, string_view>,
                    p1,
                )
            },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBase::<*const string_view, string_view>::describe_negation_to(
                    p0 as *const MatcherBase<*const string_view, string_view>,
                    p1,
                )
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringViewBasicStringView {
    pub base: MatcherBase<string_view>,
}

impl MatcherStringViewBasicStringView {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <MatcherBase<string_view>>::assign_move(
            this as *mut MatcherBase<string_view>,
            other as *mut MatcherBase<string_view>,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<string_view>>::destroy_string_view_basic_string_view(this as *mut MatcherBase<string_view>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut EqMatcher<string>) {
        <MatcherBase<string_view>>::construct_from_m(this as *mut MatcherBase<string_view>, m);
        (*this).base.base.vptr = rt::table!(MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringViewBasicStringViewVtable {
    pub destroy: unsafe fn(*mut MatcherStringViewBasicStringView),
    pub delete: unsafe fn(*mut MatcherStringViewBasicStringView),
    pub describe_to: unsafe fn(*const MatcherStringViewBasicStringView, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherStringViewBasicStringView, *mut ostream),
}

impl rt::Destroy for MatcherStringViewBasicStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherStringViewBasicStringView) { MatcherStringViewBasicStringView::destroy(this) }
}

pub static MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE: rt::Const<(
    rt::VTable<MatcherStringViewBasicStringViewVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherStringViewBasicStringViewVtable {
        destroy: MatcherStringViewBasicStringView::destroy,
        delete: |p0| unsafe {
            MatcherStringViewBasicStringView::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| unsafe {
            <MatcherBase<string_view>>::describe_to(p0 as *const MatcherBase<string_view>, p1)
        },
        describe_negation_to: |p0, p1| unsafe {
            <MatcherBase<string_view>>::describe_negation_to(p0 as *const MatcherBase<string_view>, p1)
        },
    },
},));

pub trait NewCopy: Sized {
    unsafe fn new_copy(other: *const Self) -> Self;
}

pub trait NewMove: Sized {
    unsafe fn new_move(other: *mut Self) -> Self;
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

/// The PolymorphicMatcher class template makes it easy to implement a
/// polymorphic matcher (i.e. a matcher that can match values of more
/// than one type, e.g. Eq(n) and NotNull()).
///
/// To define a polymorphic matcher, a user should provide an Impl
/// class that has a DescribeTo() method and a DescribeNegationTo()
/// method, and define a member function (or member function template)
///
///   bool MatchAndExplain(const Value& value,
///                        MatchResultListener* listener) const;
///
/// See the definition of NotNull() for a complete example.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcher<Impl> {
    pub impl_: Impl,
}

impl<Impl: Copy> PolymorphicMatcher<Impl> {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        Impl: NewCopy,
    {
        Self { impl_: <Impl as NewCopy>::new_copy(&raw const (*other).impl_) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        Impl: NewMove,
    {
        Self { impl_: <Impl as NewMove>::new_move(&raw mut (*other).impl_) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Impl: Destroy,
    {
        <Impl as Destroy>::destroy(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn new(an_impl: *const Impl) -> Self
    where
        Impl: NewCopy,
    {
        Self { impl_: <Impl as NewCopy>::new_copy(an_impl) }
    }

    #[inline]
    pub unsafe fn new_2(an_impl: Impl) -> Self { Self { impl_: an_impl } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_string_matcher(ret: *mut MatcherString, this: *const Self)
    where
        PolymorphicMatcherMonomorphicImpl<Impl, *const string>: New<Impl>,
    {
        MatcherString::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImpl<Impl, *const string>>())
                    as *mut PolymorphicMatcherMonomorphicImpl<Impl, *const string>,
                <PolymorphicMatcherMonomorphicImpl<Impl, *const string> as New<Impl>>::new(&raw const (*this).impl_),
            ) as *const MatcherInterface<*const string>,
        );
    }
}

impl<Impl: Copy> NewWithZone<*const PolymorphicMatcher<Impl>, (), false, (), (), false> for PolymorphicMatcher<Impl>
where
    Impl: NewCopy,
{
    #[inline(always)]
    unsafe fn new(other: *const Self) -> Self { PolymorphicMatcher::<Impl>::new_copy(other) }
}

impl<Impl: Copy> NewWithZone<*mut PolymorphicMatcher<Impl>, (), false, (), (), false> for PolymorphicMatcher<Impl>
where
    Impl: NewMove,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { PolymorphicMatcher::<Impl>::new_move(other) }
}

impl<Impl: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for PolymorphicMatcher<Impl>
where
    Impl: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PolymorphicMatcher::<Impl>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcherMonomorphicImpl<Impl, T> {
    pub base: MatcherInterface<T>,
    pub impl_: Impl,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcherMonomorphicImplVtable<Impl, T> {
    pub destroy: unsafe fn(*mut PolymorphicMatcherMonomorphicImpl<Impl, T>),
    pub delete: unsafe fn(*mut PolymorphicMatcherMonomorphicImpl<Impl, T>),
    pub describe_to: unsafe fn(*const PolymorphicMatcherMonomorphicImpl<Impl, T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const PolymorphicMatcherMonomorphicImpl<Impl, T>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const PolymorphicMatcherMonomorphicImpl<Impl, T>, T, *mut MatchResultListener) -> bool,
}

impl<Impl: Copy> rt::Destroy for PolymorphicMatcher<Impl>
where
    Impl: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<Impl>) { PolymorphicMatcher::<Impl>::destroy(this) }
}

pub trait New<Impl>: Sized {
    unsafe fn new(impl_: *const Impl) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcher<IsNullMatcher> as ToNodePtrMatcher: to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self) = PolymorphicMatcher::<IsNullMatcher>::to_node_ptr_matcher);

pub type PolymorphicMatcherMonomorphicImplTask =
    PolymorphicMatcherMonomorphicImpl<IsNullMatcher, *const unique_ptr<Task, default_delete<Task>>>;

pub type MonomorphicImplVtable =
    PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, *const unique_ptr<Task, default_delete<Task>>>;

#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<EndsWithMatcher, *const string> as New<EndsWithMatcher>: new(impl_: *const EndsWithMatcher) -> Self = PolymorphicMatcherMonomorphicImpl::<EndsWithMatcher, *const string>::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<HasSubstrMatcher, *const string> as New<HasSubstrMatcher>: new(impl_: *const HasSubstrMatcher) -> Self = PolymorphicMatcherMonomorphicImpl::<HasSubstrMatcher, *const string>::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<MatchesRegexMatcher, *const string> as New<MatchesRegexMatcher>: new(impl_: *const MatchesRegexMatcher) -> Self = PolymorphicMatcherMonomorphicImpl::<MatchesRegexMatcher, *const string>::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<StartsWithMatcher, *const string> as New<StartsWithMatcher>: new(impl_: *const StartsWithMatcher) -> Self = PolymorphicMatcherMonomorphicImpl::<StartsWithMatcher, *const string>::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<FieldMatcher, *const GCConfig> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = PolymorphicMatcherMonomorphicImpl::<FieldMatcher, *const GCConfig>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, *const UnorderedSetString> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = PolymorphicMatcherMonomorphicImpl::<IsEmptyMatcher, *const UnorderedSetString>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImplTask as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, *const *mut i8> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = PolymorphicMatcherMonomorphicImpl::<StrEqualityMatcher, *const *mut i8>::describe_to);

pub trait ConstructWithImpl<A0>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterface<A0>);
}

/// Creates a matcher from its implementation.
/// DEPRECATED: Especially in the generic code, prefer:
///   Matcher<T>(new MyMatcherImpl<const T&>(...));
///
/// make_matcher may create a Matcher that accepts its argument by value, which
/// leads to unnecessary copies & lack of support for non-copyable types.
#[inline]
pub unsafe fn make_matcher<T: Copy>(ret: *mut Matcher<T>, impl_: *const MatcherInterface<T>)
where
    Matcher<T>: ConstructWithImpl<T>,
{
    <Matcher<T> as ConstructWithImpl<T>>::construct(ret, impl_);
}

/// Creates a polymorphic matcher from its implementation.  This is
/// easier to use than the PolymorphicMatcher<Impl> constructor as it
/// doesn't require you to explicitly write the template argument, e.g.
///
///   make_polymorphic_matcher(foo);
/// vs
///   PolymorphicMatcher<TypeOfFoo>(foo);
#[inline]
pub unsafe fn make_polymorphic_matcher<Impl: Copy>(ret: *mut PolymorphicMatcher<Impl>, impl_: *const Impl)
where
    Impl: NewCopy,
{
    *ret = PolymorphicMatcher::<Impl>::new(impl_);
}

#[inline]
pub unsafe fn make_polymorphic_matcher_2<Impl: Copy>(impl_: Impl) -> PolymorphicMatcher<Impl> {
    PolymorphicMatcher::<Impl>::new_2(impl_)
}

/// Implements a matcher that compares a given value with a
/// pre-supplied value using one of the ==, <=, <, etc, operators.  The
/// two values being compared don't have to have the same type.
///
/// The matcher defined here is polymorphic (for example, Eq(5) can be
/// used to match an int, a short, a double, etc).  Therefore we use
/// a template type conversion operator in the implementation.
///
/// The following template definition assumes that the Rhs parameter is
/// a "bare" type (i.e. neither 'const T' nor 'T&').
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ComparisonBase<Rhs> {
    pub rhs: Rhs,
}

impl ComparisonBase<string> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self { Self { rhs: string::new_move(&raw mut (*other).rhs) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).rhs); }

    #[inline]
    pub unsafe fn from_string(rhs: *const string) -> Self { Self { rhs: string::new_copy(rhs) } }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: *const string, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call::<string>(lhs, &raw const (*this).rhs)
    }

    #[inline]
    pub unsafe fn match_and_explain_string(this: *const Self, lhs: string_view, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_string(lhs, &raw const (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_string(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<string>::desc()), c" ".as_ptr());
        universal_print_string(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_string(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<string>::negated_desc()), c" ".as_ptr());
        universal_print_string(&raw const (*this).rhs, os);
    }
}

impl<Rhs: Copy> ComparisonBase<Rhs> {
    #[inline]
    pub unsafe fn new(rhs: Rhs) -> Self { Self { rhs } }

    #[inline]
    pub unsafe fn describe_to_ostream_2(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".as_ptr());
        universal_print_4::<Rhs>(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_to_ostream(this: *const Self, os: *mut ostream)
    where
        ostream: Shl<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".as_ptr());
        universal_print::<Rhs>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream)
    where
        Rhs: PrintTo,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".as_ptr());
        universal_print_2::<Rhs, UniversalPrinter>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_ostream_2(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".as_ptr());
        universal_print_4::<Rhs>(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_ostream(this: *const Self, os: *mut ostream)
    where
        ostream: Shl<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".as_ptr());
        universal_print::<Rhs>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream)
    where
        Rhs: PrintTo,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".as_ptr());
        universal_print_2::<Rhs, UniversalPrinter>((*this).rhs, os);
    }
}

impl<T: Copy> ComparisonBase<*mut T> {
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: *mut T, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_ptr::<T>(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_ostream_3(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<*mut T>::desc()), c" ".as_ptr());
        universal_print_ptr::<*mut T, T>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_ostream_3(this: *const Self, os: *mut ostream) {
        print_str(print_str(os, EqMatcher::<*mut T>::negated_desc()), c" ".as_ptr());
        universal_print_ptr::<*mut T, T>((*this).rhs, os);
    }
}

impl<T: Copy> ComparisonBase<TNode<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: *mut Node, p2: *mut ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_t_node::<T>(lhs, (*this).rhs)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<EmbedderStackState> as MatchAndExplain<EmbedderStackState>: match_and_explain(this: *const Self, lhs: EmbedderStackState, p2: *mut ostream) -> bool = ComparisonBase::<EmbedderStackState>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<f64> as MatchAndExplain<f64>: match_and_explain(this: *const Self, lhs: f64, p2: *mut ostream) -> bool = ComparisonBase::<f64>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<f32> as MatchAndExplain<f32>: match_and_explain(this: *const Self, lhs: f32, p2: *mut ostream) -> bool = ComparisonBase::<f32>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<i32> as MatchAndExplain<i32>: match_and_explain(this: *const Self, lhs: i32, p2: *mut ostream) -> bool = ComparisonBase::<i32>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<isize> as MatchAndExplain<isize>: match_and_explain(this: *const Self, lhs: isize, p2: *mut ostream) -> bool = ComparisonBase::<isize>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<pair<UseCounterFeature, i32>> as MatchAndExplain<pair<UseCounterFeature, i32>>: match_and_explain(this: *const Self, lhs: pair<UseCounterFeature, i32>, p2: *mut ostream) -> bool = ComparisonBase::<pair<UseCounterFeature, i32>>::match_and_explain);
rt::forward!(ComparisonBase<string> as MatchAndExplain<string_view>: match_and_explain(this: *const Self, lhs: string_view, p2: *mut ostream) -> bool = ComparisonBase::<string>::match_and_explain_string);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<u8> as MatchAndExplain<u8>: match_and_explain(this: *const Self, lhs: u8, p2: *mut ostream) -> bool = ComparisonBase::<u8>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<u32> as MatchAndExplain<u32>: match_and_explain(this: *const Self, lhs: u32, p2: *mut ostream) -> bool = ComparisonBase::<u32>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<u32> as MatchAndExplain<usize>: match_and_explain(this: *const Self, lhs: usize, p2: *mut ostream) -> bool = ComparisonBase::<u32>::match_and_explain_u32);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<usize> as MatchAndExplain<usize>: match_and_explain(this: *const Self, lhs: usize, p2: *mut ostream) -> bool = ComparisonBase::<usize>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<u16> as MatchAndExplain<u16>: match_and_explain(this: *const Self, lhs: u16, p2: *mut ostream) -> bool = ComparisonBase::<u16>::match_and_explain);

impl<T: Copy> MatchAndExplain<*mut T> for ComparisonBase<*mut T> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: *mut T, p2: *mut ostream) -> bool {
        ComparisonBase::<*mut T>::match_and_explain(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<Handle<HeapObject>> as MatchAndExplain<Handle<HeapObject>>: match_and_explain(this: *const Self, lhs: Handle<HeapObject>, p2: *mut ostream) -> bool = ComparisonBase::<Handle<HeapObject>>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<MachineRepresentation> as MatchAndExplain<MachineRepresentation>: match_and_explain(this: *const Self, lhs: MachineRepresentation, p2: *mut ostream) -> bool = ComparisonBase::<MachineRepresentation>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<MachineType> as MatchAndExplain<MachineType>: match_and_explain(this: *const Self, lhs: MachineType, p2: *mut ostream) -> bool = ComparisonBase::<MachineType>::match_and_explain);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchAndExplain<*mut Node> for ComparisonBase<TNode<T>> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: *mut Node, p2: *mut ostream) -> bool {
        ComparisonBase::<TNode<T>>::match_and_explain(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<TryAbortResult> as MatchAndExplain<TryAbortResult>: match_and_explain(this: *const Self, lhs: TryAbortResult, p2: *mut ostream) -> bool = ComparisonBase::<TryAbortResult>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<NumberOperationHint> as MatchAndExplain<NumberOperationHint>: match_and_explain(this: *const Self, lhs: NumberOperationHint, p2: *mut ostream) -> bool = ComparisonBase::<NumberOperationHint>::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<*const i8> as DescribeTo_2: describe_to(this: *const Self, os: *mut ostream) = ComparisonBase::<*const i8>::describe_to_str);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<f64> as DescribeTo_2: describe_to(this: *const Self, os: *mut ostream) = ComparisonBase::<f64>::describe_to_f64);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<f32> as DescribeTo_2: describe_to(this: *const Self, os: *mut ostream) = ComparisonBase::<f32>::describe_to_f32);

impl<T: Copy> DescribeTo_2 for ComparisonBase<*mut T> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        ComparisonBase::<*mut T>::describe_to_ostream_3(this, os)
    }
}

rt::forward!(ComparisonBase<ExternalReference> as DescribeTo_2: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
rt::forward!(ComparisonBase<MachineRepresentation> as DescribeTo_2: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
rt::forward!(ComparisonBase<MachineType> as DescribeTo_2: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);

impl<T: Copy> DescribeTo_2 for ComparisonBase<TNode<T>> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut ostream) { ComparisonBase::<TNode<T>>::describe_to(this, os) }
}

rt::forward!(ComparisonBase<NumberOperationHint> as DescribeTo_2: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
rt::forward!(ComparisonBase<StoreRepresentation> as DescribeTo_2: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<*const i8> as DescribeNegationTo: describe_negation_to(this: *const Self, os: *mut ostream) = ComparisonBase::<*const i8>::describe_negation_to_str);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<f64> as DescribeNegationTo: describe_negation_to(this: *const Self, os: *mut ostream) = ComparisonBase::<f64>::describe_negation_to_f64);
#[cfg(feature = "unittests")]
rt::forward!(ComparisonBase<f32> as DescribeNegationTo: describe_negation_to(this: *const Self, os: *mut ostream) = ComparisonBase::<f32>::describe_negation_to_f32);

impl<T: Copy> DescribeNegationTo for ComparisonBase<*mut T> {
    #[inline(always)]
    unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        ComparisonBase::<*mut T>::describe_negation_to_ostream_3(this, os)
    }
}

rt::forward!(ComparisonBase<ExternalReference> as DescribeNegationTo: describe_negation_to(this: *const Self, os: *mut ostream) = Self::describe_negation_to);
rt::forward!(ComparisonBase<MachineRepresentation> as DescribeNegationTo: describe_negation_to(this: *const Self, os: *mut ostream) = Self::describe_negation_to);
rt::forward!(ComparisonBase<MachineType> as DescribeNegationTo: describe_negation_to(this: *const Self, os: *mut ostream) = Self::describe_negation_to);

impl<T: Copy> DescribeNegationTo for ComparisonBase<TNode<T>> {
    #[inline(always)]
    unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        ComparisonBase::<TNode<T>>::describe_negation_to(this, os)
    }
}

rt::forward!(ComparisonBase<NumberOperationHint> as DescribeNegationTo: describe_negation_to(this: *const Self, os: *mut ostream) = Self::describe_negation_to);
rt::forward!(ComparisonBase<StoreRepresentation> as DescribeNegationTo: describe_negation_to(this: *const Self, os: *mut ostream) = Self::describe_negation_to);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqMatcher<Rhs> {
    pub base: ComparisonBase<Rhs>,
}

impl EqMatcher<string> {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { base: ComparisonBase::<string>::new_move(other as *mut ComparisonBase<string>) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ComparisonBase::<string>::destroy(this as *mut ComparisonBase<string>); }

    #[inline]
    pub unsafe fn from_string(rhs: *const string) -> Self { Self { base: ComparisonBase::<string>::from_string(rhs) } }
}

rt::forward!(EqMatcher<string> as NewWithZone<*mut EqMatcher<string>, (), false, (), (), false>: new(other: *mut Self) -> Self = EqMatcher::<string>::new_move);
rt::forward!(EqMatcher<string> as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = EqMatcher::<string>::destroy);

impl<Rhs: Copy> EqMatcher<Rhs> {
    #[inline]
    pub unsafe fn new(rhs: Rhs) -> Self { Self { base: ComparisonBase::<Rhs>::new(rhs) } }

    #[inline]
    pub unsafe fn desc() -> *const i8 { c"is equal to".as_ptr() }

    #[inline]
    pub unsafe fn negated_desc() -> *const i8 { c"isn't equal to".as_ptr() }
}

impl rt::Destroy for EqMatcher<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqMatcher<string>) { EqMatcher::<string>::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(EqMatcher<*mut rt::c_void> as NewWithRhs<*mut rt::c_void>: new(rhs: *const *mut rt::c_void) -> Self = EqMatcher::<*mut rt::c_void>::from_mutrtcvoid);
#[cfg(feature = "unittests")]
rt::forward!(EqMatcher<FieldAccess> as NewWithRhs<FieldAccess>: new(rhs: *const FieldAccess) -> Self = EqMatcher::<FieldAccess>::from_field_access);

/// Implements polymorphic matchers MatchesRegex(regex) and
/// contains_regex(regex), which can be used as a Matcher<T> as long as
/// T can be converted to a string.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchesRegexMatcher {
    pub regex: shared_ptr<RE, *const RE>,
    pub full_match: bool,
}

#[cfg(feature = "unittests")]
impl MatchesRegexMatcher {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { regex: shared_ptr::<RE, *const RE>::new_copy((*other).regex), full_match: (*other).full_match }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { shared_ptr::<RE, *const RE>::destroy(&raw mut (*this).regex); }
}

#[cfg(feature = "unittests")]
rt::forward!(MatchesRegexMatcher as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(MatchesRegexMatcher as Destroy: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "unittests")]
impl MatchesRegexMatcher {
    #[inline]
    pub unsafe fn new(regex: *const RE, full_match: bool) -> Self {
        Self {
            regex: shared_ptr::<RE, *const RE>::with_p::<
                UniquePtrDefaultDelete<RE>,
                RE,
                shared_ptr_shared_ptr_default_delete<RE, RE>,
            >(regex),
            full_match,
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_str(
            print_str(os, if (*this).full_match { c"matches".as_ptr() } else { c"contains".as_ptr() }),
            c" regular expression ".as_ptr(),
        );
        UniversalPrinter::print_string(
            &rt::scoped(string::with_s(RE::pattern((*this).regex.arrow()), rt::zeroed!(allocator<i8>))).0,
            os,
        );
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        print_str(
            print_str(
                print_str(os, c"doesn't ".as_ptr()),
                if (*this).full_match { c"match".as_ptr() } else { c"contain".as_ptr() },
            ),
            c" regular expression ".as_ptr(),
        );
        UniversalPrinter::print_string(
            &rt::scoped(string::with_s(RE::pattern((*this).regex.arrow()), rt::zeroed!(allocator<i8>))).0,
            os,
        );
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for MatchesRegexMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatchesRegexMatcher) { MatchesRegexMatcher::destroy(this) }
}

/// Matches a string that contains regular expression 'regex'.
/// The matcher takes ownership of 'regex'.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn contains_regex(regex: *const RE) -> PolymorphicMatcher<MatchesRegexMatcher> {
    gtest_matchers::make_polymorphic_matcher(&rt::scoped(MatchesRegexMatcher::new(regex, false)).0)
}

pub trait NewWithRhs<Rhs>: Sized {
    unsafe fn new(rhs: *const Rhs) -> Self;
}

/// Creates a polymorphic matcher that matches anything equal to x.
/// Note: if the parameter of Eq() were declared as const T&, Eq("foo")
/// wouldn't compile.
#[inline]
pub unsafe fn eq<T: Copy>(x: T) -> EqMatcher<T> { EqMatcher::<T>::new(x) }

#[inline]
pub unsafe fn eq_2<T: Copy>(x: T) -> EqMatcher<T>
where
    EqMatcher<T>: NewWithRhs<T>,
{
    <EqMatcher<T> as NewWithRhs<T>>::new(&raw const x)
}

#[inline]
pub unsafe fn eq_string(ret: *mut EqMatcher<string>, x: *mut string) { *ret = EqMatcher::<string>::from_string(x); }

#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const EmbedderStackState, EmbedderStackState> as ConstructWithValue<EmbedderStackState>: construct(this: *mut Self, value: EmbedderStackState) = Matcher::<*const EmbedderStackState, EmbedderStackState>::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const f64, f64> as ConstructWithValue<f64>: construct(this: *mut Self, value: f64) = Matcher::<*const f64, f64>::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const i32, i32> as ConstructWithValue<i32>: construct(this: *mut Self, value: i32) = Matcher::<*const i32, i32>::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(MatcherUseCounterFeature as ConstructWithValue<pair<UseCounterFeature, i32>>: construct(this: *mut Self, value: pair<UseCounterFeature, i32>) = Self::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const u8, u8> as ConstructWithValue<u8>: construct(this: *mut Self, value: u8) = Matcher::<*const u8, u8>::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const u16, u16> as ConstructWithValue<u16>: construct(this: *mut Self, value: u16) = Matcher::<*const u16, u16>::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const *mut BasicBlock, *mut BasicBlock> as ConstructWithValue<*mut BasicBlock>: construct(this: *mut Self, value: *mut BasicBlock) = Matcher::<*const *mut BasicBlock, *mut BasicBlock>::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<*const *mut Node, *mut Node> as ConstructWithValue<*mut Node>: construct(this: *mut Self, value: *mut Node) = Matcher::<*const *mut Node, *mut Node>::construct_from_value);
