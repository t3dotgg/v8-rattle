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

use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_object::Object;
use crate::include::v8_platform::Task;
use crate::include::v8_value::Value;
use crate::lib::atomic::{MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED, __atomic_base, atomic};
use crate::lib::functional::EqualToVoid;
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::span::span;
use crate::lib::string::{BasicStringShortI8, CharTraitsI8, basic_string, string};
use crate::lib::tuple::{make_tuple_with_2_args, tuple, tuple_1, tuple_2, tuple_4};
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::iterator;
use crate::src::base::logging::Shl;
use crate::src::base::string_format::OpShl;
use crate::src::base::vector::Vector;
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT};
use crate::src::compiler::operator;
use crate::src::compiler::node::Node;
use crate::src::handles::handles::Handle_2;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::objects;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::BitMask;
use crate::src::regexp::regexp_bytecode_generator;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{AnythingMatcher, IsNullMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    universal_print_2, universal_print_ptr,
};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MATCHER_BASE_STRING_VTABLE, V_TABLE_STRING,
};
#[cfg(feature = "testing")]
use crate::test_::unittests::compiler::node_test_utils;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Print;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{universal_print, universal_print_3};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{RE, gtest_check_};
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
    V_TABLE_ISOLATE, V_TABLE_NODE_EQ_MATCHER, V_TABLE_NODE_EQ_MATCHER_2, V_TABLE_NODE_MATCHER_INTERFACE,
    V_TABLE_NODE_MATCHER_INTERFACE_2, V_TABLE_NODE_MATCHER_INTERFACE_3, V_TABLE_OBJECT_EQ_MATCHER, V_TABLE_PTRRTCVOID,
    V_TABLE_STR, V_TABLE_STRING_MATCHER_INTERFACE, V_TABLE_TRY_ABORT_RESULT_EQ_MATCHER,
    V_TABLE_TRY_ABORT_RESULT_MATCHER_INTERFACE, V_TABLE_UINT32_T_EQ_MATCHER, V_TABLE_WORD32_T,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ConstructF64, ConstructMatcherInterface,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::common::EmbedderStackState;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::IdleTask;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::shared_ptr_shared_ptr_default_delete;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{tuple_0, tuple_1_3};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_set::UnorderedSetString;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::functional::function_ref::FunctionRef;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::external_reference::ExternalReference;
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::Word32T;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::common_operator::IfValueParameters;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::js_operator::ContextAccess;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::linkage::CallDescriptor;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::machine_operator::{StackSlotRepresentation, StoreRepresentation};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node::{NodeInputs, NodeUses};
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, NumberOperationHint, ObjectAccess};
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ConstructWithValue, ConstructWithValueAndValue, ConstructWithValueU32, ToMatcher,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrinter;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::inspector_protocol::crdtp::status::Status;

// To implement a matcher Foo for type T, define:
//   1. a class FooMatcherMatcher that implements the matcher interface:
//     using is_gtest_matcher = void;
//     bool MatchAndExplain(const T&, std::ostream*) const;
//       (MatchResultListener* can also be used instead of std::ostream*)
//     void DescribeTo(std::ostream*) const;
//     void describe_negation_to(std::ostream*) const;
//
//   2. a factory function that creates a Matcher<T> object from a
//      FooMatcherMatcher.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchResultListener {
    pub vptr: Ptr<rt::Table>,
    pub stream: Ptr<ostream>,
}

impl MatchResultListener {
    /// Creates a listener object with the given underlying ostream.  The
    /// listener does not own the ostream, and does not dereference it
    /// in the constructor or destructor.
    #[inline]
    pub unsafe fn new(os: Ptr<ostream>) -> Self {
        Self { vptr: Ptr::new(rt::table!(MATCH_RESULT_LISTENER_VTABLE)), stream: os }
    }

    /// Streams x to the underlying ostream; does nothing if the ostream
    /// is NULL.
    #[inline]
    pub unsafe fn shl_i8<const N: usize>(&self, x: Ptr<[i8; N]>) -> Ptr<Self> {
        if !self.stream.is_null() {
            print_str(self.stream, x.cast());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl_3<T: Copy, U: Copy>(&self, x: Ptr<T>) -> Ptr<Self>
    where
        Ptr<ostream>: OpShl<T, U>,
    {
        if !self.stream.is_null() {
            <Ptr<ostream> as OpShl<T, U>>::op_shl(self.stream, *x);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl_ptr<T: Copy>(&self, x: Ptr<Ptr<T>>) -> Ptr<Self> {
        if !self.stream.is_null() {
            self.stream.shl_void((*x).cast());
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl<T: Copy>(&self, x: Ptr<T>) -> Ptr<Self>
    where
        ostream: Shl<T>,
    {
        if !self.stream.is_null() {
            <ostream as Shl<T>>::shl(&self.stream, *x);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl_2<T: Copy>(&self, x: Ptr<T>) -> Ptr<Self>
    where
        Ptr<ostream>: operator::OpShl<Ptr<T>>,
    {
        if !self.stream.is_null() {
            <Ptr<ostream> as operator::OpShl<Ptr<T>>>::op_shl(self.stream, x);
        }
        self.p()
    }

    #[inline]
    pub unsafe fn shl_4<T: Copy>(&self, x: Ptr<T>) -> Ptr<Self>
    where
        Ptr<ostream>: operator::OpShl<T>,
    {
        if !self.stream.is_null() {
            <Ptr<ostream> as operator::OpShl<T>>::op_shl(self.stream, *x);
        }
        self.p()
    }

    /// Returns the underlying ostream.
    #[inline]
    pub unsafe fn stream(&self) -> Ptr<ostream> { self.stream }

    /// Returns true if and only if the listener is interested in an explanation
    /// of the match result.  A matcher's MatchAndExplain() method can use
    /// this information to avoid generating the explanation when no one
    /// intends to hear it.
    #[inline]
    pub unsafe fn is_interested(&self) -> bool { !self.stream.is_null() }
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
        type_info: ptr::null(),
        slots: MatchResultListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[cfg(feature = "testing")]
rt::forward!(MatchResultListener as node_test_utils::Shl<Ptr<i8>>: shl(&self, x: Ptr<Ptr<i8>>) -> Ptr<MatchResultListener> = Self::shl_3::<Ptr<i8>, CharTraitsI8>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<Handle_2<HeapObject>>: shl(&self, x: Ptr<Handle_2<HeapObject>>) -> Ptr<MatchResultListener> = Self::shl_3::<Handle_2<HeapObject>, HeapObject>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<Ptr<CallDescriptor>>: shl(&self, x: Ptr<Ptr<CallDescriptor>>) -> Ptr<MatchResultListener> = Self::shl_ptr::<CallDescriptor>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<Ptr<Node>>: shl(&self, x: Ptr<Ptr<Node>>) -> Ptr<MatchResultListener> = Self::shl_ptr::<Node>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<f64>: shl(&self, x: Ptr<f64>) -> Ptr<MatchResultListener> = Self::shl::<f64>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<f32>: shl(&self, x: Ptr<f32>) -> Ptr<MatchResultListener> = Self::shl::<f32>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<i32>: shl(&self, x: Ptr<i32>) -> Ptr<MatchResultListener> = Self::shl::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<isize>: shl(&self, x: Ptr<isize>) -> Ptr<MatchResultListener> = Self::shl::<isize>);
#[cfg(feature = "testing")]
rt::forward!(MatchResultListener as node_test_utils::Shl<usize>: shl(&self, x: Ptr<usize>) -> Ptr<MatchResultListener> = Self::shl::<usize>);
#[cfg(feature = "testing")]
rt::forward!(MatchResultListener as node_test_utils::Shl<Message>: shl(&self, x: Ptr<Message>) -> Ptr<MatchResultListener> = Self::shl_2::<Message>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<ContextAccess>: shl(&self, x: Ptr<ContextAccess>) -> Ptr<MatchResultListener> = Self::shl_2::<ContextAccess>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<ElementAccess>: shl(&self, x: Ptr<ElementAccess>) -> Ptr<MatchResultListener> = Self::shl_2::<ElementAccess>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<FieldAccess>: shl(&self, x: Ptr<FieldAccess>) -> Ptr<MatchResultListener> = Self::shl_2::<FieldAccess>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<IfValueParameters>: shl(&self, x: Ptr<IfValueParameters>) -> Ptr<MatchResultListener> = Self::shl_2::<IfValueParameters>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<ObjectAccess>: shl(&self, x: Ptr<ObjectAccess>) -> Ptr<MatchResultListener> = Self::shl_2::<ObjectAccess>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<ExternalReference>: shl(&self, x: Ptr<ExternalReference>) -> Ptr<MatchResultListener> = Self::shl_4::<ExternalReference>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<MachineRepresentation>: shl(&self, x: Ptr<MachineRepresentation>) -> Ptr<MatchResultListener> = Self::shl_4::<MachineRepresentation>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<MachineType>: shl(&self, x: Ptr<MachineType>) -> Ptr<MatchResultListener> = Self::shl_4::<MachineType>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<NumberOperationHint>: shl(&self, x: Ptr<NumberOperationHint>) -> Ptr<MatchResultListener> = Self::shl_4::<NumberOperationHint>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<StackSlotRepresentation>: shl(&self, x: Ptr<StackSlotRepresentation>) -> Ptr<MatchResultListener> = Self::shl_4::<StackSlotRepresentation>);
#[cfg(feature = "unittests")]
rt::forward!(MatchResultListener as node_test_utils::Shl<StoreRepresentation>: shl(&self, x: Ptr<StoreRepresentation>) -> Ptr<MatchResultListener> = Self::shl_4::<StoreRepresentation>);

impl MatchResultListener {
    /// Makes this class abstract.
    #[inline]
    pub unsafe fn destroy(&self) {}
}

/// An instance of a subclass of this knows how to describe itself as a
/// matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherDescriberInterface {
    pub vptr: Ptr<rt::Table>,
}

impl MatcherDescriberInterface {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(MATCHER_DESCRIBER_INTERFACE_VTABLE)) } }

    #[inline]
    pub unsafe fn destroy(&self) {}

    /// Describes this matcher to an ostream.  The function should print
    /// a verb phrase that describes the property a value matching this
    /// matcher should have.  The subject of the verb phrase is the value
    /// being matched.  For example, the DescribeTo() method of the Gt(7)
    /// matcher prints "is greater than 7".
    #[inline(always)]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        ((*self.p().cast::<Ptr<MatcherDescriberInterfaceVtable>>()).describe_to)(self.p().raw(), os.raw())
    }

    #[inline(always)]
    pub unsafe fn dyn_describe_negation_to(&self, os: Ptr<ostream>) {
        ((*self.p().cast::<Ptr<MatcherDescriberInterfaceVtable>>()).describe_negation_to)(self.p().raw(), os.raw())
    }

    /// Describes the negation of this matcher to an ostream.  For
    /// example, if the description of this matcher is "is greater than
    /// 7", the negated description could be "is not greater than 7".
    /// You are not required to override this when implementing
    /// MatcherInterface, but it is highly advised so that your matcher
    /// can produce good error messages.
    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        print_str(os, c"not (".p());
        self.describe_to(os);
        print_str(os, c")".p());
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
        type_info: ptr::null(),
        slots: MatcherDescriberInterfaceVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| rt::pure_virtual(),
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        },
    },));

rt::forward!(MatcherDescriberInterface as DescribeTo<()>: describe_to(&self, os: Ptr<ostream>) = Self::describe_to);

/// The implementation of a matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherInterface<T> {
    pub base: MatcherDescriberInterface,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy] MatcherInterface<T>, base: MatcherDescriberInterface);

impl<T: Copy> MatcherInterface<T> {
    #[inline(always)]
    pub unsafe fn delete<U: Copy>(&self) {
        ((*self.p().cast::<Ptr<MatcherInterfaceVtable<T, U>>>()).delete)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherDescriberInterface::destroy(self); }
}

impl<T: Copy> MatcherInterface<Ptr<T>> {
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
    pub unsafe fn match_and_explain(&self, x: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool {
        ((*self.p().cast::<Ptr<MatcherInterfaceVtable<Ptr<T>, *const T>>>()).match_and_explain)(
            self.p().raw(),
            x.raw(),
            listener.raw(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherInterfaceVtable<T, U> {
    pub destroy: unsafe fn(*mut MatcherInterface<T>),
    pub delete: unsafe fn(*mut MatcherInterface<T>),
    pub describe_to: unsafe fn(*const MatcherInterface<T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherInterface<T>, *mut ostream),
    pub match_and_explain: unsafe fn(*const MatcherInterface<T>, U, *mut MatchResultListener) -> bool,
    pub _of: PhantomData<T>,
}

pub type MatcherInterfaceVtableTask =
    MatcherInterfaceVtable<Ptr<unique_ptr<Task, default_delete<Task>>>, *const unique_ptr<Task, default_delete<Task>>>;

pub type MatcherInterfaceVtableI32 =
    MatcherInterfaceVtable<Ptr<vector<i32, allocator<i32>>>, *const vector<i32, allocator<i32>>>;

pub type MatcherInterfaceVtableString =
    MatcherInterfaceVtable<Ptr<vector<string, allocator<string>>>, *const vector<string, allocator<string>>>;

pub type MatcherInterfaceVtableU8 =
    MatcherInterfaceVtable<Ptr<vector<u8, allocator<u8>>>, *const vector<u8, allocator<u8>>>;

pub type MatcherInterfaceVtableU16 =
    MatcherInterfaceVtable<Ptr<vector<u16, allocator<u16>>>, *const vector<u16, allocator<u16>>>;

pub type MatcherInterfaceVtableU32 = MatcherInterfaceVtable<Ptr<BitMask<u32, 16>>, *const BitMask<u32, 16>>;

pub type MatcherInterfaceVtableUsize = MatcherInterfaceVtable<Ptr<BitMask<usize, 8, 3>>, *const BitMask<usize, 8, 3>>;

impl<T: Copy> MatchAndExplainF64<Ptr<T>> for MatcherInterface<Ptr<T>> {
    #[inline(always)]
    unsafe fn match_and_explain(&self, x: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool {
        MatcherInterface::<Ptr<T>>::match_and_explain(self, x, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherInterface<Status> as MatchAndExplainF64<Status>: match_and_explain(&self, x: Status, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);

/// A match result listener that ignores the explanation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyMatchResultListener {
    pub base: MatchResultListener,
}

rt::derives!(DummyMatchResultListener, base: MatchResultListener);

impl DummyMatchResultListener {
    #[inline]
    pub unsafe fn destroy(&self) { MatchResultListener::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatchResultListener::new(Ptr::null()) };
        this.vptr = Ptr::new(rt::table!(DUMMY_MATCH_RESULT_LISTENER_VTABLE));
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
    unsafe fn destroy(this: *mut DummyMatchResultListener) { DummyMatchResultListener::destroy(&*this) }
}

pub static DUMMY_MATCH_RESULT_LISTENER_VTABLE: rt::Const<(rt::VTable<DummyMatchResultListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DummyMatchResultListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPayloadBase {
    pub ref_: atomic<i32, __atomic_base<i32>>,
}

impl SharedPayloadBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { ref_: atomic::from_value(1) } }

    #[inline]
    pub unsafe fn ref_(&self) { self.ref_.fetch_add(1, MEMORY_ORDER_RELAXED); }

    #[inline]
    pub unsafe fn unref(&self) -> bool { self.ref_.fetch_sub(1, MEMORY_ORDER_ACQ_REL) == 1 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPayload<T> {
    pub base: SharedPayloadBase,
    pub value: T,
}

rt::derives!([T: Copy] SharedPayload<T>, base: SharedPayloadBase);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> SharedPayload<unique_ptr<MatcherInterface<T>, default_delete<MatcherInterface<T>>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy<U: Copy>(&self) { self.value.destroy::<U, (), (), U>(); }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Destroy_2<U>
    for SharedPayload<unique_ptr<MatcherInterface<T>, default_delete<MatcherInterface<T>>>>
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        SharedPayload::<unique_ptr<MatcherInterface<T>, default_delete<MatcherInterface<T>>>>::destroy::<U>(self)
    }
}

#[cfg(feature = "testing")]
rt::forward!(SharedPayload<EqMatcher<string>> as Destroy_2<()>: destroy(&self) = Self::destroy);

impl<T: Copy> SharedPayload<T> {
    #[inline]
    pub unsafe fn from_move(v: Ptr<T>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { base: SharedPayloadBase::new(), value: <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(v) }
    }

    #[inline]
    pub unsafe fn destroy_with_shared<U: Copy>(shared: Ptr<SharedPayloadBase>)
    where
        Self: Destroy_2<U>,
    {
        if !shared.cast::<Self>().is_null() {
            <Self as Destroy_2<U>>::destroy(&shared.cast::<Self>());
            rt::operator_delete(shared.cast::<rt::c_void>());
        }
    }
}

impl<T: Copy> NewWithValue<unique_ptr<MatcherInterface<T>, default_delete<MatcherInterface<T>>>>
    for SharedPayload<unique_ptr<MatcherInterface<T>, default_delete<MatcherInterface<T>>>>
{
    #[inline(always)]
    unsafe fn new(v: Ptr<unique_ptr<MatcherInterface<T>, default_delete<MatcherInterface<T>>>>) -> Self {
        SharedPayload::<unique_ptr<MatcherInterface<T>, default_delete<MatcherInterface<T>>>>::from_move(v)
    }
}

#[cfg(feature = "testing")]
rt::forward!(SharedPayload<EqMatcher<string>> as NewWithValue<EqMatcher<string>>: new(v: Ptr<EqMatcher<string>>) -> Self = Self::from_move);
#[cfg(feature = "unittests")]
rt::forward!(SharedPayload<EqMatcher<FieldAccess>> as NewWithValue<EqMatcher<FieldAccess>>: new(v: Ptr<EqMatcher<FieldAccess>>) -> Self = Self::from_move_field_access);

pub trait Destroy_2<T>: Sized {
    unsafe fn destroy(&self);
}

/// An internal class for implementing Matcher<T>, which will derive
/// from it.  We put functionalities common to all Matcher<T>
/// specializations here to avoid code duplication.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase<T, U = T> {
    pub base: MatcherDescriberInterface,
    pub vtable: Ptr<MatcherBaseVTable<T, U>>,
    pub buffer: MatcherBaseBuffer<T>,
    pub _of: PhantomData<T>,
}

rt::derives!([T: Copy, U: Copy] MatcherBase<T, U>, base: MatcherDescriberInterface);

pub type MatcherBaseUseCounterFeature = MatcherBase<Ptr<pair<UseCounterFeature, i32>>, pair<UseCounterFeature, i32>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseIdleTask = MatcherBase<
    Ptr<TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
    TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseTaskTuple = MatcherBase<
    Ptr<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseIsolate = MatcherBase<Ptr<TupleIsolateLocal<Local<Object>>>, TupleIsolateLocal<Local<Object>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseIsolate_2 =
    MatcherBase<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>;

pub type MatcherBaseNode = MatcherBase<Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>, tuple<Ptr<Node>, Ptr<Node>, u32>>;

pub type MatcherBaseNode_2 = MatcherBase<
    Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
>;

pub type MatcherBaseNode_3 = MatcherBase<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>>;

pub type MatcherBaseTask =
    MatcherBase<Ptr<unique_ptr<Task, default_delete<Task>>>, unique_ptr<Task, default_delete<Task>>>;

pub type MatcherBaseI32 = MatcherBase<Ptr<vector<i32, allocator<i32>>>, vector<i32, allocator<i32>>>;

pub type MatcherBaseString = MatcherBase<Ptr<vector<string, allocator<string>>>, vector<string, allocator<string>>>;

pub type MatcherBaseU8 = MatcherBase<Ptr<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>>;

pub type MatcherBaseU16 = MatcherBase<Ptr<vector<u16, allocator<u16>>>, vector<u16, allocator<u16>>>;

pub type MatcherBaseU32 = MatcherBase<Ptr<BitMask<u32, 16>>, BitMask<u32, 16>>;

pub type MatcherBaseUsize = MatcherBase<Ptr<BitMask<usize, 8, 3>>, BitMask<usize, 8, 3>>;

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
    pub _of: PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseBuffer<T> {
    /// Add some types to give Buffer some common alignment/size use cases.
    pub ptr: Ptr<rt::c_void>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> MatcherBaseBuffer<T> {
    #[inline(always)]
    pub unsafe fn d(&self) -> Ptr<f64> { Ptr::new(&raw const self.ptr as *mut f64) }

    #[inline(always)]
    pub unsafe fn i(&self) -> Ptr<isize> { Ptr::new(&raw const self.ptr as *mut isize) }

    /// And add one for the out-of-line cases.
    #[inline(always)]
    pub unsafe fn shared(&self) -> Ptr<Ptr<SharedPayloadBase>> {
        Ptr::new(&raw const self.ptr as *mut Ptr<SharedPayloadBase>)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseValuePolicy<T, M> {
    pub _empty: u8,
    pub _of: PhantomData<(T, M)>,
}

impl<T: Copy, M: Copy> MatcherBaseValuePolicy<T, M> {
    #[inline]
    pub unsafe fn get<U: Copy>(m: Ptr<MatcherBase<T, U>>) -> Ptr<M> {
        // When inlined along with Init, need to be explicit to avoid violating
        // strict aliasing rules.
        let ptr = m.buffer.p().cast::<M>();
        ptr
    }
}

impl<T: Copy, U: Copy> MatcherBaseValuePolicy<T, EqMatcher<U>> {
    #[inline]
    pub unsafe fn init<V: Copy>(m: Ptr<MatcherBase<T, V>>, impl_: EqMatcher<U>) {
        rt::new_at(m.buffer.p().cast::<EqMatcher<U>>(), impl_);
    }
}

impl<T: Copy> MatcherBaseValuePolicy<T, AnythingMatcher> {
    #[inline]
    pub unsafe fn init<U: Copy>(m: Ptr<MatcherBase<T, U>>, impl_: AnythingMatcher) {
        m.buffer.p().cast::<AnythingMatcher>();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseValuePolicyEqMatcher<T, M> {
    pub _empty: u8,
    pub _of: PhantomData<(T, M)>,
}

impl<T: Copy, U: Copy> MatcherBaseValuePolicyEqMatcher<T, EqMatcher<U>> {
    #[inline]
    pub unsafe fn get<V: Copy>(m: Ptr<MatcherBase<T, V>>) -> Ptr<EqMatcher<U>> {
        (*m.buffer.shared()).cast::<SharedPayload<EqMatcher<U>>>().value.p()
    }

    #[inline]
    pub unsafe fn init<V: Copy>(m: Ptr<MatcherBase<T, V>>, arg: Ptr<EqMatcher<U>>)
    where
        SharedPayload<EqMatcher<U>>: NewWithValue<EqMatcher<U>>,
    {
        *m.buffer.shared().m() = rt::new_at(
            rt::operator_new(size_of::<SharedPayload<EqMatcher<U>>>()).cast::<SharedPayload<EqMatcher<U>>>(),
            <SharedPayload<EqMatcher<U>> as NewWithValue<EqMatcher<U>>>::new(arg),
        )
        .cast();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseValuePolicyPtr<T, M> {
    pub _empty: u8,
    pub _of: PhantomData<(T, M)>,
}

impl<T: Copy, U: Copy> MatcherBaseValuePolicyPtr<T, Ptr<MatcherInterface<U>>> {
    #[inline]
    pub unsafe fn get<V: Copy>(m: Ptr<MatcherBase<T, V>>) -> Ptr<MatcherInterface<U>> {
        (*m.buffer.shared())
            .cast::<SharedPayload<unique_ptr<MatcherInterface<U>, default_delete<MatcherInterface<U>>>>>()
            .value
            .deref()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init<V: Copy>(m: Ptr<MatcherBase<T, V>>, impl_: Ptr<MatcherInterface<U>>)
    where
        unique_ptr<MatcherInterface<U>, default_delete<MatcherInterface<U>>>: rt::Destroy,
    {
        *m.buffer.shared().m() = rt::new_at(
            rt::operator_new(size_of::<
                SharedPayload<unique_ptr<MatcherInterface<U>, default_delete<MatcherInterface<U>>>>,
            >())
            .cast::<SharedPayload<unique_ptr<MatcherInterface<U>, default_delete<MatcherInterface<U>>>>>(),
            SharedPayload::from_move(Ptr::to(
                &mut rt::scoped(unique_ptr::<MatcherInterface<U>, default_delete<MatcherInterface<U>>>::with_ptr(
                    impl_,
                ))
                .0,
            )),
        )
        .cast();
    }
}

impl<T: Copy, U: Copy> MatcherBase<T, U> {
    /// Returns true if and only if the matcher matches x; also explains the
    /// match result to 'listener'.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<U>, listener: Ptr<MatchResultListener>) -> bool {
        gtest_check_!(
            !self.vtable.is_null(),
            c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h",
            228,
            c"Condition vtable_ != nullptr failed. "
        );
        rt::known(self.vtable.match_and_explain)(self.p().raw(), x.raw(), listener.raw())
    }

    /// Returns true if and only if this matcher matches x.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn matches(&self, x: Ptr<U>) -> bool {
        rt::scoped!(DummyMatchResultListener, dummy = DummyMatchResultListener::new());
        self.match_and_explain(x, dummy.p().cast())
    }

    /// Describes this matcher to an ostream.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        gtest_check_!(
            !self.vtable.is_null(),
            c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h",
            240,
            c"Condition vtable_ != nullptr failed. "
        );
        rt::known(self.vtable.describe)(self.p().raw(), os.raw(), false);
    }

    /// Describes the negation of this matcher to an ostream.
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        gtest_check_!(
            !self.vtable.is_null(),
            c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h",
            246,
            c"Condition vtable_ != nullptr failed. "
        );
        rt::known(self.vtable.describe)(self.p().raw(), os.raw(), true);
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        if self.p() == other {
            return self.p();
        }
        self.dispose();
        self.m().vtable = other.vtable;
        self.m().buffer = other.buffer;
        other.m().vtable = Ptr::null();
        self.p()
    }

    #[inline]
    pub unsafe fn is_shared(&self) -> bool { !self.vtable.is_null() && self.vtable.shared_destroy.is_some() }

    /// If the implementation uses a listener, call that.
    #[inline]
    pub unsafe fn match_and_explain_impl<V: Copy, W: Copy>(
        m: Ptr<Self>,
        value: V,
        listener: Ptr<MatchResultListener>,
    ) -> bool
    where
        EqualToVoid: Call<V, W, Ptr<U>, Ptr<W>>,
    {
        MatcherBaseValuePolicy::<T, EqMatcher<W>>::get(m).match_and_explain::<U, V>(value, listener.stream())
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_eq_matcher_value_policy<P: Copy, V: Copy, W: Copy>(
        m: Ptr<Self>,
        value: V,
        listener: Ptr<MatchResultListener>,
    ) -> bool
    where
        P: Get<T, U, EqMatcher<W>>,
        EqualToVoid: Call<V, Ptr<W>, Ptr<U>, Ptr<W>>,
    {
        <P as Get<T, U, EqMatcher<W>>>::get(m).match_and_explain_2::<U, V>(value, listener.stream())
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_anything_matcher<V: Copy>(
        m: Ptr<Self>,
        value: V,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        MatcherBaseValuePolicy::<T, AnythingMatcher>::get(m).match_and_explain(value, listener.stream())
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface<V: Copy, W: Copy>(
        m: Ptr<Self>,
        value: V,
        listener: Ptr<MatchResultListener>,
    ) -> bool
    where
        W: MatchAndExplain<V>,
    {
        MatcherBaseValuePolicyPtr::<T, Ptr<MatcherInterface<V>>>::get(m).cast::<W>().match_and_explain(value, listener)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface_matcher_interface_ptr_value_policy<V: Copy>(
        m: Ptr<Self>,
        value: V,
        listener: Ptr<MatchResultListener>,
    ) -> bool
    where
        MatcherInterface<V>: MatchAndExplainF64<V>,
    {
        <MatcherInterface<V> as MatchAndExplainF64<V>>::match_and_explain(
            &MatcherBaseValuePolicyPtr::<T, Ptr<MatcherInterface<V>>>::get(m),
            value,
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_impl<V: Copy, W: Copy, X: Copy>(m: Ptr<Self>, os: Ptr<ostream>, negation: bool)
    where
        W: DescribeTo<X>,
    {
        if negation {
            MatcherBaseValuePolicyPtr::<T, Ptr<MatcherInterface<V>>>::get(m).dyn_describe_negation_to(os);
        } else {
            MatcherBaseValuePolicyPtr::<T, Ptr<MatcherInterface<V>>>::get(m).cast::<W>().describe_to(os);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_impl_eq_matcher_3(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicy::<T, EqMatcher<U>>::get(m).describe_negation_to_ostream_2(os);
        } else {
            MatcherBaseValuePolicy::<T, EqMatcher<U>>::get(m).describe_to_ostream_2(os);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_impl_eq_matcher<V: Copy>(m: Ptr<Self>, os: Ptr<ostream>, negation: bool)
    where
        UniversalPrinter: Print<V>,
    {
        if negation {
            MatcherBaseValuePolicy::<T, EqMatcher<V>>::get(m).describe_negation_to(os);
        } else {
            MatcherBaseValuePolicy::<T, EqMatcher<V>>::get(m).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_eq_matcher_2<V: Copy>(m: Ptr<Self>, os: Ptr<ostream>, negation: bool)
    where
        ostream: Shl<V>,
    {
        if negation {
            MatcherBaseValuePolicy::<T, EqMatcher<V>>::get(m).describe_negation_to_ostream(os);
        } else {
            MatcherBaseValuePolicy::<T, EqMatcher<V>>::get(m).describe_to_ostream(os);
        }
    }

    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn describe_impl_string(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<string>>::get(m).describe_negation_to_string(os);
        } else {
            MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<string>>::get(m).describe_to_string(os);
        }
    }

    #[inline]
    pub unsafe fn describe_impl_anything_matcher(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicy::<T, AnythingMatcher>::get(m).describe_negation_to(os);
        } else {
            MatcherBaseValuePolicy::<T, AnythingMatcher>::get(m).describe_to(os);
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl<P: Copy, V: Copy, W: Copy, const N: usize>(
        m: Ptr<Self>,
    ) -> Ptr<MatcherDescriberInterface>
    where
        Ptr<tuple_2<Ptr<Self>, Ptr<V>>>: regexp_bytecode_generator::Get<Ptr<W>, N, Ptr<Self>, Ptr<V>>,
        tuple_2<Ptr<Self>, Ptr<V>>: iterator::New<Ptr<Self>, Ptr<V>, Ptr<Self>, Ptr<V>>,
        P: Get<T, U, V>,
    {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        (*<Ptr<tuple_2<Ptr<Self>, Ptr<V>>> as regexp_bytecode_generator::Get<Ptr<W>, N, Ptr<Self>, Ptr<V>>>::get(
            Ptr::to(&mut make_tuple_with_2_args::<
                Ptr<MatcherBase<T, U>>,
                Ptr<V>,
                Ptr<MatcherBase<T, U>>,
                Ptr<V>,
                tuple_2<Ptr<MatcherBase<T, U>>, Ptr<V>>,
            >(m, <P as Get<T, U, V>>::get(m))),
        ))
        .cast()
    }

    #[inline]
    pub unsafe fn dispose(&self) {
        if self.is_shared() && (*self.buffer.shared()).unref() {
            rt::known(self.vtable.shared_destroy)((*self.buffer.shared()).raw());
        }
    }

    #[inline]
    pub unsafe fn init<V: Copy, W: Copy>(&self, m: Ptr<V>)
    where
        Self: GetVTable<T, U, W>,
        W: Init<T, U, V>,
    {
        self.m().vtable = <Self as GetVTable<T, U, W>>::get_v_table(self);
        <W as Init<T, U, V>>::init(self.p(), *m);
    }

    #[inline]
    pub unsafe fn init_eq_matcher<M: Copy, V: Copy>(&self, m: Ptr<EqMatcher<V>>)
    where
        Self: GetVTable<T, U, MatcherBaseValuePolicyEqMatcher<T, EqMatcher<V>>>,
        MatcherBaseValuePolicyEqMatcher<T, EqMatcher<V>>: InitString<T, U, V, M>,
    {
        self.m().vtable =
            <Self as GetVTable<T, U, MatcherBaseValuePolicyEqMatcher<T, EqMatcher<V>>>>::get_v_table(self);
        <MatcherBaseValuePolicyEqMatcher<T, EqMatcher<V>> as InitString<T, U, V, M>>::init(self.p(), m);
    }
}

impl<T: Copy> MatcherBase<Ptr<T>, T> {
    /// Returns the describer for this matcher object; retains ownership
    /// of the describer, which is only guaranteed to be alive when
    /// this matcher object is alive.
    #[inline]
    pub unsafe fn get_describer(&self) -> Ptr<MatcherDescriberInterface> {
        if self.vtable.is_null() {
            return Ptr::null();
        }
        Ptr::new(rt::known(self.vtable.get_describer)(self.p().raw()))
    }
}

impl MatcherBase<f64> {
    /// Constructs a matcher from its implementation.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct<U: Copy>(&self, mut impl_: Ptr<MatcherInterface<U>>)
    where
        unique_ptr<MatcherInterface<U>, default_delete<MatcherInterface<U>>>: rt::Destroy,
        f64: VTable_4<MatcherBaseValuePolicyPtr<f64, Ptr<MatcherInterface<U>>>>,
    {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_F64_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<f64>);
        self.init::<_, MatcherBaseValuePolicyPtr<f64, Ptr<MatcherInterface<U>>>>(impl_.p());
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(&self) -> Ptr<MatcherBaseVTable<f64>>
    where
        f64: VTable_4<P>,
    {
        <f64 as VTable_4<P>>::value().p()
    }
}

impl MatcherBase<Ptr<Node>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct<T: Copy>(&self, mut impl_: Ptr<MatcherInterface<Ptr<T>>>)
    where
        unique_ptr<MatcherInterface<Ptr<T>>, default_delete<MatcherInterface<Ptr<T>>>>: rt::Destroy,
        Ptr<Node>: VTable<MatcherBaseValuePolicyPtr<Ptr<Node>, Ptr<MatcherInterface<Ptr<T>>>>>,
    {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Node>>);
        self.init::<_, MatcherBaseValuePolicyPtr<Ptr<Node>, Ptr<MatcherInterface<Ptr<T>>>>>(impl_.p());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_value<T: Copy>(&self, m: Ptr<T>)
    where
        Ptr<Node>: VTable<MatcherBaseValuePolicy<Ptr<Node>, T>>,
        MatcherBaseValuePolicy<Ptr<Node>, T>: Init<Ptr<Node>, Ptr<Node>, T>,
    {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Node>>);
        // NOLINT
        self.init::<T, MatcherBaseValuePolicy<Ptr<Node>, T>>(m);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(&self) -> Ptr<MatcherBaseVTable<Ptr<Node>>>
    where
        Ptr<Node>: VTable<P>,
    {
        <Ptr<Node> as VTable<P>>::value().p()
    }
}

impl MatcherBase<Ptr<string>, string> {
    #[cfg(feature = "testing")]
    #[inline]
    pub unsafe fn construct_from_value<M: Copy>(&self, m: Ptr<EqMatcher<string>>)
    where
        MatcherBaseValuePolicyEqMatcher<Ptr<string>, EqMatcher<string>>: InitString<Ptr<string>, string, string, M>,
    {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_STRING_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<string>>);
        // NOLINT
        self.init_eq_matcher::<M, string>(m);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(&self) -> Ptr<MatcherBaseVTable<Ptr<string>, string>>
    where
        Ptr<string>: VTable_5<P>,
    {
        <Ptr<string> as VTable_5<P>>::value().p()
    }
}

impl MatcherBase<Ptr<Isolate>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_value<T: Copy>(&self, m: Ptr<T>)
    where
        Ptr<Isolate>: VTable_2<MatcherBaseValuePolicy<Ptr<Isolate>, T>>,
        MatcherBaseValuePolicy<Ptr<Isolate>, T>: Init<Ptr<Isolate>, Ptr<Isolate>, T>,
    {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_ISOLATE_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Isolate>>);
        // NOLINT
        self.init::<T, MatcherBaseValuePolicy<Ptr<Isolate>, T>>(m);
    }

    #[inline]
    pub unsafe fn get_v_table<T: Copy>(&self) -> Ptr<MatcherBaseVTable<Ptr<Isolate>>>
    where
        Ptr<Isolate>: VTable_2<MatcherBaseValuePolicy<Ptr<Isolate>, T>>,
    {
        <Ptr<Isolate> as VTable_2<MatcherBaseValuePolicy<Ptr<Isolate>, T>>>::value().p()
    }
}

impl MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_value<T: Copy>(&self, m: Ptr<EqMatcher<Ptr<T>>>)
    where
        Ptr<Ptr<Node>>: VTable_3<MatcherBaseValuePolicy<Ptr<Ptr<Node>>, EqMatcher<Ptr<T>>>>,
    {
        *self.p().cast::<MatcherDescriberInterface>().m() = MatcherDescriberInterface::new();
        self.m().vptr = Ptr::new(rt::table!(MATCHER_BASE_NODE_2_VTABLE));
        self.m().vtable = Ptr::null();
        self.m().buffer = rt::zeroed!(MatcherBaseBuffer<Ptr<Ptr<Node>>>);
        // NOLINT
        self.init::<_, MatcherBaseValuePolicy<Ptr<Ptr<Node>>, EqMatcher<Ptr<T>>>>(m);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(&self) -> Ptr<MatcherBaseVTable<Ptr<Ptr<Node>>, Ptr<Node>>>
    where
        Ptr<Ptr<Node>>: VTable_3<P>,
    {
        <Ptr<Ptr<Node>> as VTable_3<P>>::value().p()
    }
}

impl<T: Copy, U: Copy> MatcherBase<Ptr<T>, Ptr<U>> {
    #[inline]
    pub unsafe fn describe_impl_ptr(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicy::<Ptr<T>, EqMatcher<Ptr<U>>>::get(m).describe_negation_to_ostream_3(os);
        } else {
            MatcherBaseValuePolicy::<Ptr<T>, EqMatcher<Ptr<U>>>::get(m).describe_to_ostream_3(os);
        }
    }
}

impl<T: Copy> MatcherBase<T> {
    #[inline]
    pub unsafe fn describe_impl_matcher_interface(m: Ptr<Self>, os: Ptr<ostream>, negation: bool) {
        if negation {
            MatcherBaseValuePolicyPtr::<T, Ptr<MatcherInterface<T>>>::get(m).describe_negation_to(os);
        } else {
            MatcherBaseValuePolicyPtr::<T, Ptr<MatcherInterface<T>>>::get(m).describe_to(os);
        }
    }
}

impl MatcherBase<Ptr<f64>, f64> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(&self) -> Ptr<MatcherBaseVTable<Ptr<f64>, f64>>
    where
        Ptr<f64>: VTable_6<P>,
    {
        <Ptr<f64> as VTable_6<P>>::value().p()
    }
}

impl MatcherBase<Ptr<i32>, i32> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(&self) -> Ptr<MatcherBaseVTable<Ptr<i32>, i32>>
    where
        Ptr<i32>: VTable_10<P>,
    {
        <Ptr<i32> as VTable_10<P>>::value().p()
    }
}

impl MatcherBase<Ptr<TryAbortResult>, TryAbortResult> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(&self) -> Ptr<MatcherBaseVTable<Ptr<TryAbortResult>, TryAbortResult>>
    where
        Ptr<TryAbortResult>: VTable_7<P>,
    {
        <Ptr<TryAbortResult> as VTable_7<P>>::value().p()
    }
}

impl MatcherBase<GCConfig> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(&self) -> Ptr<MatcherBaseVTable<GCConfig>>
    where
        GCConfig: VTable_9<P>,
    {
        <GCConfig as VTable_9<P>>::value().p()
    }
}

impl MatcherBase<f32> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(&self) -> Ptr<MatcherBaseVTable<f32>>
    where
        f32: VTable_8<P>,
    {
        <f32 as VTable_8<P>>::value().p()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseVtable<T, U = T> {
    pub destroy: unsafe fn(*mut MatcherBase<T, U>),
    pub delete: unsafe fn(*mut MatcherBase<T, U>),
    pub describe_to: unsafe fn(*const MatcherBase<T, U>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherBase<T, U>, *mut ostream),
    pub _of: PhantomData<T>,
}

pub type MatcherBaseVtableUseCounterFeature =
    MatcherBaseVtable<Ptr<pair<UseCounterFeature, i32>>, pair<UseCounterFeature, i32>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVtableIdleTask = MatcherBaseVtable<
    Ptr<TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
    TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVtableTaskTuple = MatcherBaseVtable<
    Ptr<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVtableIsolate =
    MatcherBaseVtable<Ptr<TupleIsolateLocal<Local<Object>>>, TupleIsolateLocal<Local<Object>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVtableIsolate_2 =
    MatcherBaseVtable<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>;

pub type MatcherBaseVtableNode =
    MatcherBaseVtable<Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>, tuple<Ptr<Node>, Ptr<Node>, u32>>;

pub type MatcherBaseVtableNode_2 = MatcherBaseVtable<
    Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
>;

pub type MatcherBaseVtableNode_3 = MatcherBaseVtable<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>>;

pub type MatcherBaseVtableTask =
    MatcherBaseVtable<Ptr<unique_ptr<Task, default_delete<Task>>>, unique_ptr<Task, default_delete<Task>>>;

pub type MatcherBaseVtableI32 = MatcherBaseVtable<Ptr<vector<i32, allocator<i32>>>, vector<i32, allocator<i32>>>;

pub type MatcherBaseVtableString =
    MatcherBaseVtable<Ptr<vector<string, allocator<string>>>, vector<string, allocator<string>>>;

pub type MatcherBaseVtableU8 = MatcherBaseVtable<Ptr<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>>;

pub type MatcherBaseVtableU16 = MatcherBaseVtable<Ptr<vector<u16, allocator<u16>>>, vector<u16, allocator<u16>>>;

pub type MatcherBaseVtableU32 = MatcherBaseVtable<Ptr<BitMask<u32, 16>>, BitMask<u32, 16>>;

pub type MatcherBaseVtableUsize = MatcherBaseVtable<Ptr<BitMask<usize, 8, 3>>, BitMask<usize, 8, 3>>;

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<string>, string> as Construct<Ptr<i8>, Ptr<EqMatcher<Ptr<i8>>>>: construct(&self, m: Ptr<EqMatcher<Ptr<i8>>>) = Self::construct_from_value_str);

#[cfg(feature = "testing")]
impl<M: Copy> Construct<string, M> for MatcherBase<Ptr<string>, string>
where
    MatcherBaseValuePolicyEqMatcher<Ptr<string>, EqMatcher<string>>: InitString<Ptr<string>, string, string, M>,
{
    #[inline(always)]
    unsafe fn construct(&self, m: Ptr<EqMatcher<string>>) {
        MatcherBase::<Ptr<string>, string>::construct_from_value::<M>(self, m)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Ptr<i8>>, Ptr<i8>> as Destroy: destroy(&self) = Self::destroy_i8);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<EmbedderStackState>, EmbedderStackState> as Destroy: destroy(&self) = Self::destroy_embedder_stack_state);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<f64>, f64> as Destroy: destroy(&self) = Self::destroy_f64);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<i32>, i32> as Destroy: destroy(&self) = Self::destroy_i32);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature> as Destroy: destroy(&self) = Self::destroy_use_counter_feature_map);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseUseCounterFeature as Destroy: destroy(&self) = Self::destroy_use_counter_feature_pair);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<span<i32>>, span<i32>> as Destroy: destroy(&self) = Self::destroy_i32_span);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<tuple_0>, tuple_0> as Destroy: destroy(&self) = Self::destroy_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TupleEmbedderStackState>, TupleEmbedderStackState> as Destroy: destroy(&self) = Self::destroy_embedder_stack_state_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TupleGCConfig>, TupleGCConfig> as Destroy: destroy(&self) = Self::destroy_gc_config_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TupleF64>, TupleF64> as Destroy: destroy(&self) = Self::destroy_f64_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseIdleTask as Destroy: destroy(&self) = Self::destroy_idle_task_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseTaskTuple as Destroy: destroy(&self) = Self::destroy_task_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TupleTask>, TupleTask> as Destroy: destroy(&self) = Self::destroy_task_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<tuple_1_3>, tuple_1_3> as Destroy: destroy(&self) = Self::destroy_usize_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TupleIsolateU32>, TupleIsolateU32> as Destroy: destroy(&self) = Self::destroy_isolate_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseIsolate as Destroy: destroy(&self) = Self::destroy_isolate_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseIsolate_2 as Destroy: destroy(&self) = Self::destroy_isolate_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>> as Destroy: destroy(&self) = Self::destroy_isolate_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TupleFnFunctionRef>, TupleFnFunctionRef> as Destroy: destroy(&self) = Self::destroy_fn_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseNode as Destroy: destroy(&self) = Self::destroy_node_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseNode_2 as Destroy: destroy(&self) = Self::destroy_node_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseNode_3 as Destroy: destroy(&self) = Self::destroy_node_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>> as Destroy: destroy(&self) = Self::destroy_node_tuple);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseTask as Destroy: destroy(&self) = Self::destroy_task);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<UnorderedSetString>, UnorderedSetString> as Destroy: destroy(&self) = Self::destroy_string_unordered_set);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseI32 as Destroy: destroy(&self) = Self::destroy_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseString as Destroy: destroy(&self) = Self::destroy_string_vector);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseU8 as Destroy: destroy(&self) = Self::destroy_u8_vector);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseU16 as Destroy: destroy(&self) = Self::destroy_u16_vector);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<u8>, u8> as Destroy: destroy(&self) = Self::destroy_u8);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<u32>, u32> as Destroy: destroy(&self) = Self::destroy_u32);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<[u32; 4]>, [u32; 4]> as Destroy: destroy(&self) = Self::destroy_u32_array);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<usize>, usize> as Destroy: destroy(&self) = Self::destroy_usize);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<u16>, u16> as Destroy: destroy(&self) = Self::destroy_u16);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Local<Value>>, Local<Value>> as Destroy: destroy(&self) = Self::destroy_value);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<SourceLocation>, SourceLocation> as Destroy: destroy(&self) = Self::destroy_source_location);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Vector<i32>>, Vector<i32>> as Destroy: destroy(&self) = Self::destroy_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<Context>>, TNode<Context>> as Destroy: destroy(&self) = Self::destroy_context);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<Int32T>>, TNode<Int32T>> as Destroy: destroy(&self) = Self::destroy_int32_t);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>> as Destroy: destroy(&self) = Self::destroy_int_ptr_t);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<objects::Object>>, TNode<objects::Object>> as Destroy: destroy(&self) = Self::destroy_object_t_node);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<Smi>>, TNode<Smi>> as Destroy: destroy(&self) = Self::destroy_smi);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<Uint32T>>, TNode<Uint32T>> as Destroy: destroy(&self) = Self::destroy_uint32_t);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>> as Destroy: destroy(&self) = Self::destroy_uint_ptr_t);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TryAbortResult>, TryAbortResult> as Destroy: destroy(&self) = Self::destroy_try_abort_result);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<BasicBlockVector>, BasicBlockVector> as Destroy: destroy(&self) = Self::destroy_basic_block_vector);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<NodeVector>, NodeVector> as Destroy: destroy(&self) = Self::destroy_node_vector);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<BasicBlock>, BasicBlock> as Destroy: destroy(&self) = Self::destroy_basic_block);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<CallDescriptor>> as Destroy: destroy(&self) = Self::destroy_call_descriptor);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<NodeInputs>, NodeInputs> as Destroy: destroy(&self) = Self::destroy_node_inputs);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<NodeUses>, NodeUses> as Destroy: destroy(&self) = Self::destroy_node_uses);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseU32 as Destroy: destroy(&self) = Self::destroy_u32_bit_mask);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseUsize as Destroy: destroy(&self) = Self::destroy_usize_bit_mask);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Status>, Status> as Destroy: destroy(&self) = Self::destroy_status);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<EmbedderStackState> as Destroy: destroy(&self) = Self::destroy_embedder_stack_state);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<GCConfig> as Destroy: destroy(&self) = Self::destroy_gc_config);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<f64> as Destroy: destroy(&self) = Self::destroy_f64);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<f32> as Destroy: destroy(&self) = Self::destroy_f32);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<i32> as Destroy: destroy(&self) = Self::destroy_i32);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<isize> as Destroy: destroy(&self) = Self::destroy_isize);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<unique_ptr<IdleTask, default_delete<IdleTask>>> as Destroy: destroy(&self) = Self::destroy_idle_task);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<unique_ptr<Task, default_delete<Task>>> as Destroy: destroy(&self) = Self::destroy_task);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<u32> as Destroy: destroy(&self) = Self::destroy_u32);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<usize> as Destroy: destroy(&self) = Self::destroy_usize);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Isolate>> as Destroy: destroy(&self) = Self::destroy_isolate);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Local<Object>> as Destroy: destroy(&self) = Self::destroy_object_local);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Local<SharedArrayBuffer>> as Destroy: destroy(&self) = Self::destroy_shared_array_buffer);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<FunctionRef<unsafe fn(usize) -> bool>> as Destroy: destroy(&self) = Self::destroy_fn);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<ExternalReference> as Destroy: destroy(&self) = Self::destroy_external_reference);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Handle_2<HeapObject>> as Destroy: destroy(&self) = Self::destroy_heap_object);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<MachineRepresentation> as Destroy: destroy(&self) = Self::destroy_machine_representation);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<MachineType> as Destroy: destroy(&self) = Self::destroy_machine_type);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>> as Destroy: destroy(&self) = Self::destroy_basic_block_ptr);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<ContextAccess> as Destroy: destroy(&self) = Self::destroy_context_access);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<ElementAccess> as Destroy: destroy(&self) = Self::destroy_element_access);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<FieldAccess> as Destroy: destroy(&self) = Self::destroy_field_access);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<IfValueParameters> as Destroy: destroy(&self) = Self::destroy_if_value_parameters);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Node>> as Destroy: destroy(&self) = Self::destroy_node);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>> as Destroy: destroy(&self) = Self::destroy_node);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<NumberOperationHint> as Destroy: destroy(&self) = Self::destroy_number_operation_hint);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<ObjectAccess> as Destroy: destroy(&self) = Self::destroy_object_access);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<StackSlotRepresentation> as Destroy: destroy(&self) = Self::destroy_stack_slot_representation);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<StoreRepresentation> as Destroy: destroy(&self) = Self::destroy_store_representation);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Status> as Destroy: destroy(&self) = Self::destroy_status);

pub type MatcherBaseVTableUseCounterFeature =
    MatcherBaseVTable<Ptr<pair<UseCounterFeature, i32>>, pair<UseCounterFeature, i32>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVTableIdleTask = MatcherBaseVTable<
    Ptr<TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
    TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVTableTaskTuple = MatcherBaseVTable<
    Ptr<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVTableIsolate =
    MatcherBaseVTable<Ptr<TupleIsolateLocal<Local<Object>>>, TupleIsolateLocal<Local<Object>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseVTableIsolate_2 =
    MatcherBaseVTable<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>;

pub type MatcherBaseVTableNode =
    MatcherBaseVTable<Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>, tuple<Ptr<Node>, Ptr<Node>, u32>>;

pub type MatcherBaseVTableNode_2 = MatcherBaseVTable<
    Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
>;

pub type MatcherBaseVTableNode_3 = MatcherBaseVTable<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>>;

pub type MatcherBaseVTableTask =
    MatcherBaseVTable<Ptr<unique_ptr<Task, default_delete<Task>>>, unique_ptr<Task, default_delete<Task>>>;

pub type MatcherBaseVTableI32 = MatcherBaseVTable<Ptr<vector<i32, allocator<i32>>>, vector<i32, allocator<i32>>>;

pub type MatcherBaseVTableString =
    MatcherBaseVTable<Ptr<vector<string, allocator<string>>>, vector<string, allocator<string>>>;

pub type MatcherBaseVTableU8 = MatcherBaseVTable<Ptr<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>>;

pub type MatcherBaseVTableU16 = MatcherBaseVTable<Ptr<vector<u16, allocator<u16>>>, vector<u16, allocator<u16>>>;

pub type MatcherBaseVTableU32 = MatcherBaseVTable<Ptr<BitMask<u32, 16>>, BitMask<u32, 16>>;

pub type MatcherBaseVTableUsize = MatcherBaseVTable<Ptr<BitMask<usize, 8, 3>>, BitMask<usize, 8, 3>>;

pub trait Get<T, U, V>: Sized {
    unsafe fn get(m: Ptr<MatcherBase<T, U>>) -> Ptr<V>;
}

pub trait MatchAndExplain<T>: Sized {
    unsafe fn match_and_explain(&self, x: T, listener: Ptr<MatchResultListener>) -> bool;
}

pub trait MatchAndExplainF64<T>: Sized {
    unsafe fn match_and_explain(&self, x: T, listener: Ptr<MatchResultListener>) -> bool;
}

pub trait DescribeTo<T>: Sized {
    unsafe fn describe_to(&self, os: Ptr<ostream>);
}

pub trait VTable_9<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<GCConfig>>;
}

pub trait VTable_4<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f64>>;
}

pub trait VTable_7<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<Ptr<TryAbortResult>, TryAbortResult>>;
}

pub trait VTable_2<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Isolate>>>;
}

pub trait VTable<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>>;
}

pub trait VTable_10<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<Ptr<i32>, i32>>;
}

pub trait VTable_5<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<Ptr<string>, string>>;
}

pub trait VTable_3<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Ptr<Node>>, Ptr<Node>>>;
}

pub trait VTable_8<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f32>>;
}

pub trait VTable_6<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<Ptr<f64>, f64>>;
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Ptr<i8>>, Ptr<i8>> as GetVTable<Ptr<Ptr<i8>>, Ptr<i8>, MatcherBaseValuePolicyPtr<Ptr<Ptr<i8>>, Ptr<MatcherInterface<Ptr<Ptr<i8>>>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Ptr<i8>>, Ptr<i8>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<EmbedderStackState>, EmbedderStackState> as GetVTable<Ptr<EmbedderStackState>, EmbedderStackState, MatcherBaseValuePolicy<Ptr<EmbedderStackState>, EqMatcher<EmbedderStackState>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<EmbedderStackState>, EmbedderStackState>> = Self::get_v_table);

impl<P: Copy> GetVTable<Ptr<f64>, f64, P> for MatcherBase<Ptr<f64>, f64>
where
    Ptr<f64>: VTable_6<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<f64>, f64>> {
        MatcherBase::<Ptr<f64>, f64>::get_v_table::<P>(self)
    }
}

impl<P: Copy> GetVTable<Ptr<i32>, i32, P> for MatcherBase<Ptr<i32>, i32>
where
    Ptr<i32>: VTable_10<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<i32>, i32>> {
        MatcherBase::<Ptr<i32>, i32>::get_v_table::<P>(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature> as GetVTable<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature, MatcherBaseValuePolicyPtr<Ptr<MapI32UseCounterFeature>, Ptr<MatcherInterface<Ptr<MapI32UseCounterFeature>>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseUseCounterFeature as GetVTable<Ptr<pair<UseCounterFeature, i32>>, pair<UseCounterFeature, i32>, MatcherBaseValuePolicyUseCounterFeature>: get_v_table(&self) -> Ptr<MatcherBaseVTableUseCounterFeature> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<span<i32>>, span<i32>> as GetVTable<Ptr<span<i32>>, span<i32>, MatcherBaseValuePolicyPtrI32Span>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<span<i32>>, span<i32>>> = Self::get_v_table);

impl<P: Copy> GetVTable<Ptr<string>, string, P> for MatcherBase<Ptr<string>, string>
where
    Ptr<string>: VTable_5<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<string>, string>> {
        MatcherBase::<Ptr<string>, string>::get_v_table::<P>(self)
    }
}

#[cfg(feature = "testing")]
rt::forward!(MatcherBase<Ptr<string_view>, string_view> as GetVTable<Ptr<string_view>, string_view, MatcherBaseValuePolicyEqMatcher<Ptr<string_view>, EqMatcher<string>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<string_view>, string_view>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<tuple_0>, tuple_0> as GetVTable<Ptr<tuple_0>, tuple_0, MatcherBaseValuePolicy<Ptr<tuple_0>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<tuple_0>, tuple_0>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TupleGCConfig>, TupleGCConfig> as GetVTable<Ptr<TupleGCConfig>, TupleGCConfig, MatcherBaseValuePolicy<Ptr<TupleGCConfig>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TupleGCConfig>, TupleGCConfig>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TupleF64>, TupleF64> as GetVTable<Ptr<TupleF64>, TupleF64, MatcherBaseValuePolicy<Ptr<TupleF64>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TupleF64>, TupleF64>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseTaskTuple as GetVTable<Ptr<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>, TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>, MatcherBaseValuePolicyTaskTuple>: get_v_table(&self) -> Ptr<MatcherBaseVTableTaskTuple> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<tuple_1_3>, tuple_1_3> as GetVTable<Ptr<tuple_1_3>, tuple_1_3, MatcherBaseValuePolicy<Ptr<tuple_1_3>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<tuple_1_3>, tuple_1_3>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TupleIsolateU32>, TupleIsolateU32> as GetVTable<Ptr<TupleIsolateU32>, TupleIsolateU32, MatcherBaseValuePolicy<Ptr<TupleIsolateU32>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TupleIsolateU32>, TupleIsolateU32>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseIsolate as GetVTable<Ptr<TupleIsolateLocal<Local<Object>>>, TupleIsolateLocal<Local<Object>>, MatcherBaseValuePolicy<Ptr<TupleIsolateLocal<Local<Object>>>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTableIsolate> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseIsolate_2 as GetVTable<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, TupleIsolateLocal<Local<SharedArrayBuffer>>, MatcherBaseValuePolicy<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTableIsolate_2> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>> as GetVTable<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>, MatcherBaseValuePolicy<Ptr<tuple_1<Ptr<Isolate>>>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseNode_2 as GetVTable<Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, MatcherBaseValuePolicyNode>: get_v_table(&self) -> Ptr<MatcherBaseVTableNode_2> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseNode_3 as GetVTable<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>, MatcherBaseValuePolicy<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTableNode_3> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>> as GetVTable<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>, MatcherBaseValuePolicy<Ptr<tuple_1<Ptr<Node>>>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseTask as GetVTable<Ptr<unique_ptr<Task, default_delete<Task>>>, unique_ptr<Task, default_delete<Task>>, MatcherBaseValuePolicyPtrTask>: get_v_table(&self) -> Ptr<MatcherBaseVTableTask> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<UnorderedSetString>, UnorderedSetString> as GetVTable<Ptr<UnorderedSetString>, UnorderedSetString, MatcherBaseValuePolicyPtr<Ptr<UnorderedSetString>, Ptr<MatcherInterface<Ptr<UnorderedSetString>>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<UnorderedSetString>, UnorderedSetString>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseI32 as GetVTable<Ptr<vector<i32, allocator<i32>>>, vector<i32, allocator<i32>>, MatcherBaseValuePolicyPtrI32Vector>: get_v_table(&self) -> Ptr<MatcherBaseVTableI32> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseString as GetVTable<Ptr<vector<string, allocator<string>>>, vector<string, allocator<string>>, MatcherBaseValuePolicyPtrString>: get_v_table(&self) -> Ptr<MatcherBaseVTableString> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseU8 as GetVTable<Ptr<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>, MatcherBaseValuePolicyPtrU8>: get_v_table(&self) -> Ptr<MatcherBaseVTableU8> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseU16 as GetVTable<Ptr<vector<u16, allocator<u16>>>, vector<u16, allocator<u16>>, MatcherBaseValuePolicyPtrU16>: get_v_table(&self) -> Ptr<MatcherBaseVTableU16> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<u8>, u8> as GetVTable<Ptr<u8>, u8, MatcherBaseValuePolicy<Ptr<u8>, EqMatcher<u8>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<u8>, u8>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<u32>, u32> as GetVTable<Ptr<u32>, u32, MatcherBaseValuePolicy<Ptr<u32>, EqMatcher<u32>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<u32>, u32>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<[u32; 4]>, [u32; 4]> as GetVTable<Ptr<[u32; 4]>, [u32; 4], MatcherBaseValuePolicyPtrU32Array>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<[u32; 4]>, [u32; 4]>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<usize>, usize> as GetVTable<Ptr<usize>, usize, MatcherBaseValuePolicy<Ptr<usize>, EqMatcher<u32>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<usize>, usize>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<u16>, u16> as GetVTable<Ptr<u16>, u16, MatcherBaseValuePolicy<Ptr<u16>, EqMatcher<u16>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<u16>, u16>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Local<Value>>, Local<Value>> as GetVTable<Ptr<Local<Value>>, Local<Value>, MatcherBaseValuePolicyPtrValue>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Local<Value>>, Local<Value>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<SourceLocation>, SourceLocation> as GetVTable<Ptr<SourceLocation>, SourceLocation, MatcherBaseValuePolicy<Ptr<SourceLocation>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<SourceLocation>, SourceLocation>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Vector<i32>>, Vector<i32>> as GetVTable<Ptr<Vector<i32>>, Vector<i32>, MatcherBaseValuePolicyPtrI32Vector_2>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Vector<i32>>, Vector<i32>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<Context>>, TNode<Context>> as GetVTable<Ptr<TNode<Context>>, TNode<Context>, MatcherBaseValuePolicyPtrContext>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<Context>>, TNode<Context>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<Int32T>>, TNode<Int32T>> as GetVTable<Ptr<TNode<Int32T>>, TNode<Int32T>, MatcherBaseValuePolicyPtrInt32T>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<Int32T>>, TNode<Int32T>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>> as GetVTable<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>, MatcherBaseValuePolicyPtrIntPtrT>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<objects::Object>>, TNode<objects::Object>> as GetVTable<Ptr<TNode<objects::Object>>, TNode<objects::Object>, MatcherBaseValuePolicyPtrObject>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<objects::Object>>, TNode<objects::Object>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<Smi>>, TNode<Smi>> as GetVTable<Ptr<TNode<Smi>>, TNode<Smi>, MatcherBaseValuePolicyPtrSmi>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<Smi>>, TNode<Smi>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<Uint32T>>, TNode<Uint32T>> as GetVTable<Ptr<TNode<Uint32T>>, TNode<Uint32T>, MatcherBaseValuePolicyPtrUint32T>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<Uint32T>>, TNode<Uint32T>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>> as GetVTable<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>, MatcherBaseValuePolicyPtrUintPtrT>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>> = Self::get_v_table);

impl<P: Copy> GetVTable<Ptr<TryAbortResult>, TryAbortResult, P> for MatcherBase<Ptr<TryAbortResult>, TryAbortResult>
where
    Ptr<TryAbortResult>: VTable_7<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<TryAbortResult>, TryAbortResult>> {
        MatcherBase::<Ptr<TryAbortResult>, TryAbortResult>::get_v_table::<P>(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<BasicBlockVector>, BasicBlockVector> as GetVTable<Ptr<BasicBlockVector>, BasicBlockVector, MatcherBaseValuePolicyPtr<Ptr<BasicBlockVector>, Ptr<MatcherInterface<Ptr<BasicBlockVector>>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<BasicBlockVector>, BasicBlockVector>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<NodeVector>, NodeVector> as GetVTable<Ptr<NodeVector>, NodeVector, MatcherBaseValuePolicyPtr<Ptr<NodeVector>, Ptr<MatcherInterface<Ptr<NodeVector>>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<NodeVector>, NodeVector>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<BasicBlock>, BasicBlock> as GetVTable<Ptr<BasicBlock>, BasicBlock, MatcherBaseValuePolicyPtr<Ptr<BasicBlock>, Ptr<MatcherInterface<Ptr<BasicBlock>>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<BasicBlock>, BasicBlock>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<CallDescriptor>> as GetVTable<Ptr<CallDescriptor>, Ptr<CallDescriptor>, MatcherBaseValuePolicy<Ptr<CallDescriptor>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<CallDescriptor>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<NodeInputs>, NodeInputs> as GetVTable<Ptr<NodeInputs>, NodeInputs, MatcherBaseValuePolicyPtr<Ptr<NodeInputs>, Ptr<MatcherInterface<Ptr<NodeInputs>>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<NodeInputs>, NodeInputs>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<NodeUses>, NodeUses> as GetVTable<Ptr<NodeUses>, NodeUses, MatcherBaseValuePolicyPtr<Ptr<NodeUses>, Ptr<MatcherInterface<Ptr<NodeUses>>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<NodeUses>, NodeUses>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseU32 as GetVTable<Ptr<BitMask<u32, 16>>, BitMask<u32, 16>, MatcherBaseValuePolicyPtrU32BitMask>: get_v_table(&self) -> Ptr<MatcherBaseVTableU32> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseUsize as GetVTable<Ptr<BitMask<usize, 8, 3>>, BitMask<usize, 8, 3>, MatcherBaseValuePolicyPtrUsize>: get_v_table(&self) -> Ptr<MatcherBaseVTableUsize> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Status>, Status> as GetVTable<Ptr<Status>, Status, MatcherBaseValuePolicyPtr<Ptr<Status>, Ptr<MatcherInterface<Ptr<Status>>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Status>, Status>> = Self::get_v_table);

impl<P: Copy> GetVTable<GCConfig, GCConfig, P> for MatcherBase<GCConfig>
where
    GCConfig: VTable_9<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<GCConfig>> { <MatcherBase<GCConfig>>::get_v_table::<P>(self) }
}

impl<P: Copy> GetVTable<f64, f64, P> for MatcherBase<f64>
where
    f64: VTable_4<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<f64>> { <MatcherBase<f64>>::get_v_table::<P>(self) }
}

impl<P: Copy> GetVTable<f32, f32, P> for MatcherBase<f32>
where
    f32: VTable_8<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<f32>> { <MatcherBase<f32>>::get_v_table::<P>(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<i32> as GetVTable<i32, i32, MatcherBaseValuePolicy<i32, EqMatcher<i32>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<i32>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<isize> as GetVTable<isize, isize, MatcherBaseValuePolicy<isize, EqMatcher<isize>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<isize>> = Self::get_v_table);
#[cfg(feature = "testing")]
rt::forward!(MatcherBase<string> as GetVTable<string, string, MatcherBaseValuePolicyEqMatcher<string, EqMatcher<string>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<string>> = Self::get_v_table);
#[cfg(feature = "testing")]
rt::forward!(MatcherBase<string_view> as GetVTable<string_view, string_view, MatcherBaseValuePolicyEqMatcher<string_view, EqMatcher<string>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<string_view>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<unique_ptr<Task, default_delete<Task>>> as GetVTable<unique_ptr<Task, default_delete<Task>>, unique_ptr<Task, default_delete<Task>>, MatcherBaseValuePolicyTask>: get_v_table(&self) -> Ptr<MatcherBaseVTable<unique_ptr<Task, default_delete<Task>>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<u32> as GetVTable<u32, u32, MatcherBaseValuePolicy<u32, EqMatcher<u32>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<u32>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<usize> as GetVTable<usize, usize, MatcherBaseValuePolicy<usize, EqMatcher<usize>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<usize>> = Self::get_v_table);

impl<T: Copy> GetVTable<Ptr<Isolate>, Ptr<Isolate>, MatcherBaseValuePolicy<Ptr<Isolate>, T>>
    for MatcherBase<Ptr<Isolate>>
where
    Ptr<Isolate>: VTable_2<MatcherBaseValuePolicy<Ptr<Isolate>, T>>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Isolate>>> {
        <MatcherBase<Ptr<Isolate>>>::get_v_table::<T>(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Local<Object>> as GetVTable<Local<Object>, Local<Object>, MatcherBaseValuePolicy<Local<Object>, AnythingMatcher>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Local<Object>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Local<SharedArrayBuffer>> as GetVTable<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>, MatcherBaseValuePolicySharedArrayBuffer>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Local<SharedArrayBuffer>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<ExternalReference> as GetVTable<ExternalReference, ExternalReference, MatcherBaseValuePolicy<ExternalReference, EqMatcher<ExternalReference>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<ExternalReference>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Handle_2<HeapObject>> as GetVTable<Handle_2<HeapObject>, Handle_2<HeapObject>, MatcherBaseValuePolicyHeapObject>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Handle_2<HeapObject>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<MachineRepresentation> as GetVTable<MachineRepresentation, MachineRepresentation, MatcherBaseValuePolicy<MachineRepresentation, EqMatcher<MachineRepresentation>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<MachineRepresentation>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<MachineType> as GetVTable<MachineType, MachineType, MatcherBaseValuePolicy<MachineType, EqMatcher<MachineType>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<MachineType>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>> as GetVTable<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>, MatcherBaseValuePolicy<Ptr<Ptr<BasicBlock>>, EqMatcher<Ptr<BasicBlock>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<FieldAccess> as GetVTable<FieldAccess, FieldAccess, MatcherBaseValuePolicyEqMatcher<FieldAccess, EqMatcher<FieldAccess>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<FieldAccess>> = Self::get_v_table);

impl<P: Copy> GetVTable<Ptr<Node>, Ptr<Node>, P> for MatcherBase<Ptr<Node>>
where
    Ptr<Node>: VTable<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Node>>> {
        <MatcherBase<Ptr<Node>>>::get_v_table::<P>(self)
    }
}

impl<P: Copy> GetVTable<Ptr<Ptr<Node>>, Ptr<Node>, P> for MatcherBase<Ptr<Ptr<Node>>, Ptr<Node>>
where
    Ptr<Ptr<Node>>: VTable_3<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<Ptr<Ptr<Node>>, Ptr<Node>>> {
        MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::get_v_table::<P>(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<NumberOperationHint> as GetVTable<NumberOperationHint, NumberOperationHint, MatcherBaseValuePolicy<NumberOperationHint, EqMatcher<NumberOperationHint>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<NumberOperationHint>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<StoreRepresentation> as GetVTable<StoreRepresentation, StoreRepresentation, MatcherBaseValuePolicy<StoreRepresentation, EqMatcher<StoreRepresentation>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<StoreRepresentation>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBase<Status> as GetVTable<Status, Status, MatcherBaseValuePolicyPtr<Status, Ptr<MatcherInterface<Status>>>>: get_v_table(&self) -> Ptr<MatcherBaseVTable<Status>> = Self::get_v_table);
#[cfg(feature = "unittests")]
rt::forward!(GCConfig as VTable_9<MatcherBaseValuePolicy<GCConfig, AnythingMatcher>>: value() -> &'static rt::Const<MatcherBaseVTable<GCConfig>> = &V_TABLE_ANYTHING_MATCHER_GC_CONFIG);
#[cfg(feature = "unittests")]
rt::forward!(GCConfig as VTable_9<MatcherBaseValuePolicyPtr<GCConfig, Ptr<MatcherInterface<Ptr<GCConfig>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<GCConfig>> = &V_TABLE_GC_CONFIG);
#[cfg(feature = "unittests")]
rt::forward!(f64 as VTable_4<MatcherBaseValuePolicy<f64, EqMatcher<f64>>>: value() -> &'static rt::Const<MatcherBaseVTable<f64>> = &V_TABLE_F64_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(f64 as VTable_4<MatcherBaseValuePolicyPtr<f64, Ptr<MatcherInterface<Ptr<f64>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<f64>> = &V_TABLE_F64_MATCHER_INTERFACE_2);
#[cfg(feature = "unittests")]
rt::forward!(f64 as VTable_4<MatcherBaseValuePolicyPtr<f64, Ptr<MatcherInterface<f64>>>>: value() -> &'static rt::Const<MatcherBaseVTable<f64>> = &V_TABLE_F64_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TryAbortResult> as VTable_7<MatcherBaseValuePolicy<Ptr<TryAbortResult>, EqMatcher<TryAbortResult>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<TryAbortResult>, TryAbortResult>> = &V_TABLE_TRY_ABORT_RESULT_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TryAbortResult> as VTable_7<MatcherBaseValuePolicyPtr<Ptr<TryAbortResult>, Ptr<MatcherInterface<Ptr<TryAbortResult>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<TryAbortResult>, TryAbortResult>> = &V_TABLE_TRY_ABORT_RESULT_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Isolate> as VTable_2<MatcherBaseValuePolicy<Ptr<Isolate>, EqMatcher<Ptr<Isolate>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Isolate>>> = &V_TABLE_ISOLATE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Isolate> as VTable_2<MatcherBaseValuePolicy<Ptr<Isolate>, AnythingMatcher>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Isolate>>> = &V_TABLE_ANYTHING_MATCHER_ISOLATE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicyPtr<Ptr<Node>, Ptr<MatcherInterface<Ptr<Node>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_NODE_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<Context>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_CONTEXT_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<Uint32T>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_UINT32_T_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicy<Ptr<Node>, AnythingMatcher>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_ANYTHING_MATCHER_NODE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<Word32T>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_WORD32_T);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<IntPtrT>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_INT_PTR_T_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicyPtr<Ptr<Node>, Ptr<MatcherInterface<Ptr<Ptr<Node>>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_NODE_MATCHER_INTERFACE_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<Ptr<Node>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_NODE_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<objects::Object>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_OBJECT_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Node> as VTable<MatcherBaseValuePolicy<Ptr<Node>, EqMatcher<TNode<HeapObject>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Node>>> = &V_TABLE_HEAP_OBJECT_T_NODE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<i32> as VTable_10<MatcherBaseValuePolicyPtr<Ptr<i32>, Ptr<MatcherInterface<Ptr<i32>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<i32>, i32>> = &V_TABLE_I32_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<i32> as VTable_10<MatcherBaseValuePolicy<Ptr<i32>, EqMatcher<i32>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<i32>, i32>> = &V_TABLE_I32_EQ_MATCHER_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<string> as VTable_5<MatcherBaseValuePolicy<Ptr<string>, EqMatcher<Ptr<i8>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<string>, string>> = &V_TABLE_STR);
#[cfg(feature = "testing")]
rt::forward!(Ptr<string> as VTable_5<MatcherBaseValuePolicyEqMatcher<Ptr<string>, EqMatcher<string>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<string>, string>> = &V_TABLE_STRING);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<string> as VTable_5<MatcherBaseValuePolicyPtr<Ptr<string>, Ptr<MatcherInterface<Ptr<string>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<string>, string>> = &V_TABLE_STRING_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Ptr<Node>> as VTable_3<MatcherBaseValuePolicy<Ptr<Ptr<Node>>, EqMatcher<Ptr<rt::c_void>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Ptr<Node>>, Ptr<Node>>> = &V_TABLE_PTRRTCVOID);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Ptr<Node>> as VTable_3<MatcherBaseValuePolicy<Ptr<Ptr<Node>>, EqMatcher<Ptr<Node>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Ptr<Node>>, Ptr<Node>>> = &V_TABLE_NODE_EQ_MATCHER_2);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Ptr<Node>> as VTable_3<MatcherBaseValuePolicyPtr<Ptr<Ptr<Node>>, Ptr<MatcherInterface<Ptr<Ptr<Node>>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<Ptr<Node>>, Ptr<Node>>> = &V_TABLE_NODE_MATCHER_INTERFACE_3);
#[cfg(feature = "unittests")]
rt::forward!(f32 as VTable_8<MatcherBaseValuePolicy<f32, EqMatcher<f32>>>: value() -> &'static rt::Const<MatcherBaseVTable<f32>> = &V_TABLE_F32_EQ_MATCHER);
#[cfg(feature = "unittests")]
rt::forward!(f32 as VTable_8<MatcherBaseValuePolicyPtr<f32, Ptr<MatcherInterface<Ptr<f32>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<f32>> = &V_TABLE_F32_MATCHER_INTERFACE);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<f64> as VTable_6<MatcherBaseValuePolicyPtr<Ptr<f64>, Ptr<MatcherInterface<Ptr<f64>>>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<f64>, f64>> = &V_TABLE_F64_MATCHER_INTERFACE_3);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<f64> as VTable_6<MatcherBaseValuePolicy<Ptr<f64>, EqMatcher<f64>>>: value() -> &'static rt::Const<MatcherBaseVTable<Ptr<f64>, f64>> = &V_TABLE_F64_EQ_MATCHER_2);

#[cfg(feature = "unittests")]
pub type MatcherBaseBufferIdleTask =
    MatcherBaseBuffer<Ptr<TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseBufferTask = MatcherBaseBuffer<Ptr<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>>;

pub type MatcherBaseBufferNode = MatcherBaseBuffer<Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>>;

pub type MatcherBaseValuePolicyUseCounterFeature =
    MatcherBaseValuePolicy<Ptr<pair<UseCounterFeature, i32>>, EqMatcher<pair<UseCounterFeature, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseValuePolicyTaskTuple =
    MatcherBaseValuePolicy<Ptr<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>, AnythingMatcher>;

pub type MatcherBaseValuePolicyNode =
    MatcherBaseValuePolicy<Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, AnythingMatcher>;

pub type MatcherBaseValuePolicyTask = MatcherBaseValuePolicy<unique_ptr<Task, default_delete<Task>>, AnythingMatcher>;

pub type MatcherBaseValuePolicySharedArrayBuffer =
    MatcherBaseValuePolicy<Local<SharedArrayBuffer>, EqMatcher<Local<SharedArrayBuffer>>>;

pub type MatcherBaseValuePolicyHeapObject =
    MatcherBaseValuePolicy<Handle_2<HeapObject>, EqMatcher<Handle_2<HeapObject>>>;

impl<T: Copy, U: Copy, M: Copy> Get<T, U, M> for MatcherBaseValuePolicy<T, M> {
    #[inline(always)]
    unsafe fn get(m: Ptr<MatcherBase<T, U>>) -> Ptr<M> { MatcherBaseValuePolicy::<T, M>::get::<U>(m) }
}

impl<T: Copy, V: Copy, U: Copy> Init<T, V, EqMatcher<U>> for MatcherBaseValuePolicy<T, EqMatcher<U>> {
    #[inline(always)]
    unsafe fn init(m: Ptr<MatcherBase<T, V>>, impl_: EqMatcher<U>) {
        MatcherBaseValuePolicy::<T, EqMatcher<U>>::init::<V>(m, impl_)
    }
}

impl<T: Copy, U: Copy> Init<T, U, AnythingMatcher> for MatcherBaseValuePolicy<T, AnythingMatcher> {
    #[inline(always)]
    unsafe fn init(m: Ptr<MatcherBase<T, U>>, impl_: AnythingMatcher) {
        MatcherBaseValuePolicy::<T, AnythingMatcher>::init::<U>(m, impl_)
    }
}

impl<T: Copy, V: Copy, U: Copy> Get<T, V, EqMatcher<U>> for MatcherBaseValuePolicyEqMatcher<T, EqMatcher<U>> {
    #[inline(always)]
    unsafe fn get(m: Ptr<MatcherBase<T, V>>) -> Ptr<EqMatcher<U>> {
        MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<U>>::get::<V>(m)
    }
}

pub trait NewWithValue<T>: Sized {
    unsafe fn new(v: Ptr<T>) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseValuePolicyEqMatcher<Ptr<string>, EqMatcher<string>> as InitString<Ptr<string>, string, string, Ptr<EqMatcher<string>>>: init(m: Ptr<MatcherBase<Ptr<string>, string>>, arg: Ptr<EqMatcher<string>>) = Self::init_string);

impl<T: Copy, V: Copy, U: Copy> InitString<T, V, U, EqMatcher<U>> for MatcherBaseValuePolicyEqMatcher<T, EqMatcher<U>>
where
    SharedPayload<EqMatcher<U>>: NewWithValue<EqMatcher<U>>,
{
    #[inline(always)]
    unsafe fn init(m: Ptr<MatcherBase<T, V>>, arg: Ptr<EqMatcher<U>>) {
        MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<U>>::init::<V>(m, arg)
    }
}

pub type MatcherBaseValuePolicyPtrI32Span =
    MatcherBaseValuePolicyPtr<Ptr<span<i32>>, Ptr<MatcherInterface<Ptr<span<i32>>>>>;

pub type MatcherBaseValuePolicyPtrTask = MatcherBaseValuePolicyPtr<
    Ptr<unique_ptr<Task, default_delete<Task>>>,
    Ptr<MatcherInterface<Ptr<unique_ptr<Task, default_delete<Task>>>>>,
>;

pub type MatcherBaseValuePolicyPtrI32Vector = MatcherBaseValuePolicyPtr<
    Ptr<vector<i32, allocator<i32>>>,
    Ptr<MatcherInterface<Ptr<vector<i32, allocator<i32>>>>>,
>;

pub type MatcherBaseValuePolicyPtrString = MatcherBaseValuePolicyPtr<
    Ptr<vector<string, allocator<string>>>,
    Ptr<MatcherInterface<Ptr<vector<string, allocator<string>>>>>,
>;

pub type MatcherBaseValuePolicyPtrU8 =
    MatcherBaseValuePolicyPtr<Ptr<vector<u8, allocator<u8>>>, Ptr<MatcherInterface<Ptr<vector<u8, allocator<u8>>>>>>;

pub type MatcherBaseValuePolicyPtrU16 = MatcherBaseValuePolicyPtr<
    Ptr<vector<u16, allocator<u16>>>,
    Ptr<MatcherInterface<Ptr<vector<u16, allocator<u16>>>>>,
>;

pub type MatcherBaseValuePolicyPtrU32Array =
    MatcherBaseValuePolicyPtr<Ptr<[u32; 4]>, Ptr<MatcherInterface<Ptr<[u32; 4]>>>>;

pub type MatcherBaseValuePolicyPtrValue =
    MatcherBaseValuePolicyPtr<Ptr<Local<Value>>, Ptr<MatcherInterface<Ptr<Local<Value>>>>>;

pub type MatcherBaseValuePolicyPtrI32Vector_2 =
    MatcherBaseValuePolicyPtr<Ptr<Vector<i32>>, Ptr<MatcherInterface<Ptr<Vector<i32>>>>>;

pub type MatcherBaseValuePolicyPtrContext =
    MatcherBaseValuePolicyPtr<Ptr<TNode<Context>>, Ptr<MatcherInterface<Ptr<TNode<Context>>>>>;

pub type MatcherBaseValuePolicyPtrInt32T =
    MatcherBaseValuePolicyPtr<Ptr<TNode<Int32T>>, Ptr<MatcherInterface<Ptr<TNode<Int32T>>>>>;

pub type MatcherBaseValuePolicyPtrIntPtrT =
    MatcherBaseValuePolicyPtr<Ptr<TNode<IntPtrT>>, Ptr<MatcherInterface<Ptr<TNode<IntPtrT>>>>>;

pub type MatcherBaseValuePolicyPtrObject =
    MatcherBaseValuePolicyPtr<Ptr<TNode<objects::Object>>, Ptr<MatcherInterface<Ptr<TNode<objects::Object>>>>>;

pub type MatcherBaseValuePolicyPtrSmi =
    MatcherBaseValuePolicyPtr<Ptr<TNode<Smi>>, Ptr<MatcherInterface<Ptr<TNode<Smi>>>>>;

pub type MatcherBaseValuePolicyPtrUint32T =
    MatcherBaseValuePolicyPtr<Ptr<TNode<Uint32T>>, Ptr<MatcherInterface<Ptr<TNode<Uint32T>>>>>;

pub type MatcherBaseValuePolicyPtrUintPtrT =
    MatcherBaseValuePolicyPtr<Ptr<TNode<UintPtrT>>, Ptr<MatcherInterface<Ptr<TNode<UintPtrT>>>>>;

pub type MatcherBaseValuePolicyPtrU32BitMask =
    MatcherBaseValuePolicyPtr<Ptr<BitMask<u32, 16>>, Ptr<MatcherInterface<Ptr<BitMask<u32, 16>>>>>;

pub type MatcherBaseValuePolicyPtrUsize =
    MatcherBaseValuePolicyPtr<Ptr<BitMask<usize, 8, 3>>, Ptr<MatcherInterface<Ptr<BitMask<usize, 8, 3>>>>>;

impl<T: Copy, V: Copy, U: Copy> Get<T, V, MatcherInterface<U>>
    for MatcherBaseValuePolicyPtr<T, Ptr<MatcherInterface<U>>>
{
    #[inline(always)]
    unsafe fn get(m: Ptr<MatcherBase<T, V>>) -> Ptr<MatcherInterface<U>> {
        MatcherBaseValuePolicyPtr::<T, Ptr<MatcherInterface<U>>>::get::<V>(m)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, V: Copy, U: Copy> Init<T, V, Ptr<MatcherInterface<U>>>
    for MatcherBaseValuePolicyPtr<T, Ptr<MatcherInterface<U>>>
where
    unique_ptr<MatcherInterface<U>, default_delete<MatcherInterface<U>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn init(m: Ptr<MatcherBase<T, V>>, impl_: Ptr<MatcherInterface<U>>) {
        MatcherBaseValuePolicyPtr::<T, Ptr<MatcherInterface<U>>>::init::<V>(m, impl_)
    }
}

pub trait GetVTable<T, U, P>: Sized {
    unsafe fn get_v_table(&self) -> Ptr<MatcherBaseVTable<T, U>>;
}

pub trait Init<T, U, M>: Sized {
    unsafe fn init(m: Ptr<MatcherBase<T, U>>, impl_: M);
}

pub trait InitString<T, U, V, Arg>: Sized {
    unsafe fn init(m: Ptr<MatcherBase<T, U>>, arg: Ptr<EqMatcher<V>>);
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

/// A Matcher<T> is a copyable and IMMUTABLE (except by assignment)
/// object that can check whether a value of type T matches.  The
/// implementation of Matcher<T> is just a std::shared_ptr to const
/// MatcherInterface<T>.  Don't inherit from Matcher!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher<A0, T = A0> {
    pub base: MatcherBase<A0, T>,
    pub _of: PhantomData<A0>,
}

rt::derives!([A0: Copy, T: Copy] Matcher<A0, T>, base: MatcherBase<A0, T>);

impl<A0: Copy, T: Copy> Matcher<A0, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MatcherBase<A0, T>: Destroy,
    {
        <MatcherBase<A0, T> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        MatcherBase::<A0, T>::assign_move(self, other.cast());
        self.p()
    }
}

impl<T: Copy, U: Copy> Matcher<Ptr<T>, U> {
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<MatcherVtable<Ptr<T>, Self>>>()).destroy)(self.p().raw())
    }
}

pub type MatcherUseCounterFeature = Matcher<Ptr<pair<UseCounterFeature, i32>>, pair<UseCounterFeature, i32>>;

#[cfg(feature = "unittests")]
pub type MatcherIdleTask = Matcher<
    Ptr<TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>>,
    TupleUniquePtr<unique_ptr<IdleTask, default_delete<IdleTask>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherTaskTuple = Matcher<
    Ptr<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>,
    TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherIsolate = Matcher<Ptr<TupleIsolateLocal<Local<Object>>>, TupleIsolateLocal<Local<Object>>>;

#[cfg(feature = "unittests")]
pub type MatcherIsolate_2 =
    Matcher<Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, TupleIsolateLocal<Local<SharedArrayBuffer>>>;

pub type MatcherNode = Matcher<Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>, tuple<Ptr<Node>, Ptr<Node>, u32>>;

pub type MatcherNode_2 = Matcher<
    Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
>;

pub type MatcherNode_3 = Matcher<Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>>;

pub type MatcherTask = Matcher<Ptr<unique_ptr<Task, default_delete<Task>>>, unique_ptr<Task, default_delete<Task>>>;

pub type MatcherI32Vector = Matcher<Ptr<vector<i32, allocator<i32>>>, vector<i32, allocator<i32>>>;

pub type MatcherStringVector = Matcher<Ptr<vector<string, allocator<string>>>, vector<string, allocator<string>>>;

pub type MatcherU8 = Matcher<Ptr<vector<u8, allocator<u8>>>, vector<u8, allocator<u8>>>;

pub type MatcherU16 = Matcher<Ptr<vector<u16, allocator<u16>>>, vector<u16, allocator<u16>>>;

pub type MatcherU32 = Matcher<Ptr<BitMask<u32, 16>>, BitMask<u32, 16>>;

pub type MatcherUsize = Matcher<Ptr<BitMask<usize, 8, 3>>, BitMask<usize, 8, 3>>;

#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<i32>, i32> as NewWithZone<Ptr<Matcher<Ptr<i32>, i32>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<i32>, i32>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(MatcherUseCounterFeature as NewWithZone<Ptr<MatcherUseCounterFeature>, false, (), (), (), false>: new(other: Ptr<MatcherUseCounterFeature>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<u8>, u8> as NewWithZone<Ptr<Matcher<Ptr<u8>, u8>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<u8>, u8>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<u32>, u32> as NewWithZone<Ptr<Matcher<Ptr<u32>, u32>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<u32>, u32>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<u16>, u16> as NewWithZone<Ptr<Matcher<Ptr<u16>, u16>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<u16>, u16>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<SourceLocation>, SourceLocation> as NewWithZone<Ptr<Matcher<Ptr<SourceLocation>, SourceLocation>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<SourceLocation>, SourceLocation>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TryAbortResult>, TryAbortResult> as NewWithZone<Ptr<Matcher<Ptr<TryAbortResult>, TryAbortResult>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<TryAbortResult>, TryAbortResult>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<EmbedderStackState> as gmock_matchers::NewCopy: new_copy(other: Ptr<Matcher<EmbedderStackState>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<GCConfig> as NewWithZone<Ptr<Matcher<GCConfig>>, false, (), (), (), false>: new(other: Ptr<Matcher<GCConfig>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<f64> as NewWithZone<Ptr<Matcher<f64>>, false, (), (), (), false>: new(other: Ptr<Matcher<f64>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>> as NewWithZone<Ptr<Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>>, false, (), (), (), false>: new(other: Ptr<Matcher<unique_ptr<IdleTask, default_delete<IdleTask>>>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<unique_ptr<Task, default_delete<Task>>> as NewWithZone<Ptr<Matcher<unique_ptr<Task, default_delete<Task>>>>, false, (), (), (), false>: new(other: Ptr<Matcher<unique_ptr<Task, default_delete<Task>>>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<u32> as NewWithZone<Ptr<Matcher<u32>>, false, (), (), (), false>: new(other: Ptr<Matcher<u32>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<usize> as NewWithZone<Ptr<Matcher<usize>>, false, (), (), (), false>: new(other: Ptr<Matcher<usize>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Isolate>> as NewWithZone<Ptr<Matcher<Ptr<Isolate>>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<Isolate>>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Local<Object>> as NewWithZone<Ptr<Matcher<Local<Object>>>, false, (), (), (), false>: new(other: Ptr<Matcher<Local<Object>>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Local<SharedArrayBuffer>> as NewWithZone<Ptr<Matcher<Local<SharedArrayBuffer>>>, false, (), (), (), false>: new(other: Ptr<Matcher<Local<SharedArrayBuffer>>>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<FunctionRef<unsafe fn(usize) -> bool>> as gmock_matchers::NewCopy: new_copy(other: Ptr<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>> as NewWithZone<Ptr<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Node>> as NewWithZone<Ptr<Matcher<Ptr<Node>>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<Node>>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Ptr<Node>>, Ptr<Node>> as NewWithZone<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>, false, (), (), (), false>: new(other: Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Status> as NewWithZone<Ptr<Matcher<Status>>, false, (), (), (), false>: new(other: Ptr<Matcher<Status>>) -> Self = Self::new_move);

#[cfg(not(feature = "libv8.so"))]
impl Matcher<Ptr<Isolate>> {
    /// NOLINT
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_value_void<T: Copy>(&self, m: Ptr<T>)
    where
        Ptr<Isolate>: VTable_2<MatcherBaseValuePolicy<Ptr<Isolate>, T>>,
        MatcherBaseValuePolicy<Ptr<Isolate>, T>: Init<Ptr<Isolate>, Ptr<Isolate>, T>,
    {
        <MatcherBase<Ptr<Isolate>>>::construct_from_value::<T>(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_ISOLATE_VTABLE));
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Matcher<Ptr<Node>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_value_void<T: Copy>(&self, m: Ptr<T>)
    where
        Ptr<Node>: VTable<MatcherBaseValuePolicy<Ptr<Node>, T>>,
        MatcherBaseValuePolicy<Ptr<Node>, T>: Init<Ptr<Node>, Ptr<Node>, T>,
    {
        <MatcherBase<Ptr<Node>>>::construct_from_value::<T>(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_VTABLE));
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Matcher<Ptr<Ptr<Node>>, Ptr<Node>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_value_void<T: Copy>(&self, m: Ptr<EqMatcher<Ptr<T>>>)
    where
        Ptr<Ptr<Node>>: VTable_3<MatcherBaseValuePolicy<Ptr<Ptr<Node>>, EqMatcher<Ptr<T>>>>,
    {
        MatcherBase::<Ptr<Ptr<Node>>, Ptr<Node>>::construct_from_value::<T>(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_NODE_2_VTABLE));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherVtable<A0, T = Matcher<A0, A0>> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub describe_to: unsafe fn(*const T, *mut ostream),
    pub describe_negation_to: unsafe fn(*const T, *mut ostream),
    pub _of: PhantomData<A0>,
}

impl<A0: Copy, T: Copy> rt::Destroy for Matcher<A0, T>
where
    MatcherBase<A0, T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher<A0, T>) { Matcher::<A0, T>::destroy(&*this) }
}

pub type MatcherVtableI32Span = MatcherVtable<Ptr<span<i32>>, Matcher<Ptr<span<i32>>, span<i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherVtableTaskTuple =
    MatcherVtable<Ptr<TupleUniquePtr<unique_ptr<Task, default_delete<Task>>>>, MatcherTaskTuple>;

pub type MatcherVtableIsolate =
    MatcherVtable<Ptr<tuple_1<Ptr<Isolate>>>, Matcher<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>>;

pub type MatcherVtableNode = MatcherVtable<Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, MatcherNode_2>;

pub type MatcherVtableNode_2 =
    MatcherVtable<Ptr<tuple_1<Ptr<Node>>>, Matcher<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>>>;

pub type MatcherVtableTask = MatcherVtable<Ptr<unique_ptr<Task, default_delete<Task>>>, MatcherTask>;

pub type MatcherVtableI32Vector = MatcherVtable<Ptr<vector<i32, allocator<i32>>>, MatcherI32Vector>;

pub type MatcherVtableString = MatcherVtable<Ptr<vector<string, allocator<string>>>, MatcherStringVector>;

pub type MatcherVtableU8 = MatcherVtable<Ptr<vector<u8, allocator<u8>>>, MatcherU8>;

pub type MatcherVtableU16 = MatcherVtable<Ptr<vector<u16, allocator<u16>>>, MatcherU16>;

pub type MatcherVtableU32 = MatcherVtable<Ptr<[u32; 4]>, Matcher<Ptr<[u32; 4]>, [u32; 4]>>;

pub type MatcherVtableValue = MatcherVtable<Ptr<Local<Value>>, Matcher<Ptr<Local<Value>>, Local<Value>>>;

pub type MatcherVtableI32Vector_2 = MatcherVtable<Ptr<Vector<i32>>, Matcher<Ptr<Vector<i32>>, Vector<i32>>>;

pub type MatcherVtableContext = MatcherVtable<Ptr<TNode<Context>>, Matcher<Ptr<TNode<Context>>, TNode<Context>>>;

pub type MatcherVtableInt32T = MatcherVtable<Ptr<TNode<Int32T>>, Matcher<Ptr<TNode<Int32T>>, TNode<Int32T>>>;

pub type MatcherVtableIntPtrT = MatcherVtable<Ptr<TNode<IntPtrT>>, Matcher<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>>>;

pub type MatcherVtableObject =
    MatcherVtable<Ptr<TNode<objects::Object>>, Matcher<Ptr<TNode<objects::Object>>, TNode<objects::Object>>>;

pub type MatcherVtableSmi = MatcherVtable<Ptr<TNode<Smi>>, Matcher<Ptr<TNode<Smi>>, TNode<Smi>>>;

pub type MatcherVtableUint32T = MatcherVtable<Ptr<TNode<Uint32T>>, Matcher<Ptr<TNode<Uint32T>>, TNode<Uint32T>>>;

pub type MatcherVtableUintPtrT = MatcherVtable<Ptr<TNode<UintPtrT>>, Matcher<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>>>;

pub type MatcherVtableUsize = MatcherVtable<Ptr<BitMask<usize, 8, 3>>, MatcherUsize>;

#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Ptr<i8>>, Ptr<i8>> as ConstructWithImplI8<Ptr<i8>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<Ptr<i8>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<f64>, f64> as ConstructF64<f64>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<f64>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<i32>, i32> as ConstructMatcherInterface<i32>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<i32>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<span<i32>>, span<i32>> as gmock_matchers::Construct<span<i32>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<span<i32>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(MatcherTask as ConstructMatcherInterface<unique_ptr<Task, default_delete<Task>>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<unique_ptr<Task, default_delete<Task>>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<UnorderedSetString>, UnorderedSetString> as ConstructMatcherInterface<UnorderedSetString>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<UnorderedSetString>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(MatcherI32Vector as gmock_matchers::Construct<vector<i32, allocator<i32>>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<vector<i32, allocator<i32>>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(MatcherStringVector as gmock_matchers::Construct<vector<string, allocator<string>>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<vector<string, allocator<string>>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(MatcherU8 as gmock_matchers::Construct<vector<u8, allocator<u8>>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<vector<u8, allocator<u8>>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(MatcherU16 as gmock_matchers::Construct<vector<u16, allocator<u16>>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<vector<u16, allocator<u16>>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<[u32; 4]>, [u32; 4]> as gmock_matchers::Construct<[u32; 4]>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<[u32; 4]>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Local<Value>>, Local<Value>> as ConstructF64<Local<Value>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<Local<Value>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Vector<i32>>, Vector<i32>> as gmock_matchers::Construct<Vector<i32>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<Vector<i32>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TNode<Context>>, TNode<Context>> as ConstructMatcherInterface<TNode<Context>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<Context>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TNode<Int32T>>, TNode<Int32T>> as ConstructMatcherInterface<TNode<Int32T>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<Int32T>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TNode<IntPtrT>>, TNode<IntPtrT>> as ConstructMatcherInterface<TNode<IntPtrT>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<IntPtrT>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TNode<objects::Object>>, TNode<objects::Object>> as ConstructMatcherInterface<TNode<objects::Object>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<objects::Object>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TNode<Smi>>, TNode<Smi>> as ConstructMatcherInterface<TNode<Smi>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<Smi>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TNode<Uint32T>>, TNode<Uint32T>> as ConstructMatcherInterface<TNode<Uint32T>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<Uint32T>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TNode<UintPtrT>>, TNode<UintPtrT>> as ConstructMatcherInterface<TNode<UintPtrT>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<TNode<UintPtrT>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TryAbortResult>, TryAbortResult> as ConstructMatcherInterface<TryAbortResult>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<TryAbortResult>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<BasicBlockVector>, BasicBlockVector> as gmock_matchers::Construct<BasicBlockVector>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<BasicBlockVector>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<NodeVector>, NodeVector> as gmock_matchers::Construct<NodeVector>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<NodeVector>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<BasicBlock>, BasicBlock> as gmock_matchers::Construct<BasicBlock>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<BasicBlock>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<NodeInputs>, NodeInputs> as gmock_matchers::Construct<NodeInputs>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<NodeInputs>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<NodeUses>, NodeUses> as gmock_matchers::Construct<NodeUses>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<NodeUses>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(MatcherU32 as gmock_matchers::Construct<BitMask<u32, 16>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<BitMask<u32, 16>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(MatcherUsize as gmock_matchers::Construct<BitMask<usize, 8, 3>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<BitMask<usize, 8, 3>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Status>, Status> as ConstructMatcherInterface<Status>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<Status>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<GCConfig> as ConstructWithImplI8<GCConfig>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<GCConfig>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<f64> as ConstructF64<f64>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<f64>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Node>> as ConstructMatcherInterface<Ptr<Node>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<Ptr<Node>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Ptr<Node>>, Ptr<Node>> as ConstructMatcherInterface<Ptr<Node>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<Ptr<Node>>>>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<f64> as ConstructWithImpl<f64>: construct(&self, impl_: Ptr<MatcherInterface<f64>>) = Self::construct_from_as);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Node>> as ConstructWithImpl<Ptr<Node>>: construct(&self, impl_: Ptr<MatcherInterface<Ptr<Node>>>) = Self::construct_from_as);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Status> as ConstructWithImpl<Status>: construct(&self, impl_: Ptr<MatcherInterface<Status>>) = Self::construct_from_as);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<tuple_0>, tuple_0> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TupleGCConfig>, TupleGCConfig> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TupleF64>, TupleF64> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(MatcherTaskTuple as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<tuple_1_3>, tuple_1_3> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TupleIsolateU32>, TupleIsolateU32> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(MatcherIsolate as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(MatcherIsolate_2 as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<tuple_1<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(MatcherNode_2 as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(MatcherNode_3 as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<tuple_1<Ptr<Node>>>, tuple_1<Ptr<Node>>> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<usize>, usize> as ConstructWithValueU32<u32, Ptr<EqMatcher<u32>>>: construct(&self, m: Ptr<EqMatcher<u32>>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<TryAbortResult>, TryAbortResult> as ConstructWithValueU32<TryAbortResult, Ptr<EqMatcher<TryAbortResult>>>: construct(&self, m: Ptr<EqMatcher<TryAbortResult>>) = Self::construct_from_value_void);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<GCConfig> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ConstructWithValue<T, U> for Matcher<Ptr<Isolate>>
where
    Ptr<Isolate>: VTable_2<MatcherBaseValuePolicy<Ptr<Isolate>, T>>,
    MatcherBaseValuePolicy<Ptr<Isolate>, T>: Init<Ptr<Isolate>, Ptr<Isolate>, T>,
{
    #[inline(always)]
    unsafe fn construct(&self, m: Ptr<T>) { <Matcher<Ptr<Isolate>>>::construct_from_value_void::<T>(self, m) }
}

#[cfg(feature = "unittests")]
rt::forward!(Matcher<Local<Object>> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>: construct(&self, m: Ptr<AnythingMatcher>) = Self::construct_from_value_void);

/// The following two specializations allow the user to write str
/// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string
/// matcher is expected.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherString {
    pub base: MatcherBase<Ptr<string>, string>,
}

#[cfg(feature = "testing")]
rt::derives!(MatcherString, base: MatcherBase<Ptr<string>, string>);

#[cfg(feature = "testing")]
impl MatcherString {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBase::<Ptr<string>, string>::new_copy(other.cast()) };
        this.vptr = Ptr::new(rt::table!(MATCHER_STRING_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        let mut this = Self { base: MatcherBase::<Ptr<string>, string>::new_move(other.cast()) };
        this.vptr = Ptr::new(rt::table!(MATCHER_STRING_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        MatcherBase::<Ptr<string>, string>::assign_move(self, other.cast());
        self.p()
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) { ((*self.p().cast::<Ptr<MatcherStringVtable>>()).destroy)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherBase::<Ptr<string>, string>::destroy_string(self); }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherString as NewWithZone<Ptr<MatcherString>, false, (), (), (), false>: new(other: Ptr<MatcherString>) -> Self = Self::new_copy);

#[cfg(feature = "testing")]
impl MatcherString {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<string>>>) {
        MatcherBase::<Ptr<string>, string>::construct(self, impl_);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STRING_VTABLE));
    }

    #[inline]
    pub unsafe fn construct_from_value<M: Copy, T: Copy>(&self, m: Ptr<EqMatcher<T>>)
    where
        MatcherBase<Ptr<string>, string>: Construct<T, M>,
    {
        <MatcherBase<Ptr<string>, string> as Construct<T, M>>::construct(self, m);
        self.m().vptr = Ptr::new(rt::table!(MATCHER_STRING_VTABLE));
    }
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringVtable {
    pub destroy: unsafe fn(*mut MatcherString),
    pub delete: unsafe fn(*mut MatcherString),
    pub describe_to: unsafe fn(*const MatcherString, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherString, *mut ostream),
}

#[cfg(feature = "testing")]
impl rt::Destroy for MatcherString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherString) { MatcherString::destroy(&*this) }
}

#[cfg(feature = "testing")]
pub static MATCHER_STRING_VTABLE: rt::Const<(rt::VTable<MatcherStringVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherStringVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<string>, string>).describe_to(Ptr::new(p1))
        },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<Ptr<string>, string>).describe_negation_to(Ptr::new(p1))
        },
    },
},));

pub trait Construct<T, M>: Sized {
    unsafe fn construct(&self, m: Ptr<EqMatcher<T>>);
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringBasicString {
    pub base: MatcherBase<string>,
}

#[cfg(feature = "testing")]
rt::derives!(MatcherStringBasicString, base: MatcherBase<string>);

#[cfg(feature = "testing")]
impl MatcherStringBasicString {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        <MatcherBase<string>>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { <MatcherBase<string>>::destroy_string_basic_string(self); }
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringBasicStringVtable {
    pub destroy: unsafe fn(*mut MatcherStringBasicString),
    pub delete: unsafe fn(*mut MatcherStringBasicString),
    pub describe_to: unsafe fn(*const MatcherStringBasicString, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherStringBasicString, *mut ostream),
}

#[cfg(feature = "testing")]
impl rt::Destroy for MatcherStringBasicString {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherStringBasicString) { MatcherStringBasicString::destroy(&*this) }
}

#[cfg(feature = "testing")]
pub static MATCHER_STRING_BASIC_STRING_VTABLE: rt::Const<(rt::VTable<MatcherStringBasicStringVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherStringBasicStringVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<string>).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<string>).describe_negation_to(Ptr::new(p1))
            },
        },
    },));

/// The following two specializations allow the user to write str
/// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string_view
/// matcher is expected.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringView {
    pub base: MatcherBase<Ptr<string_view>, string_view>,
}

#[cfg(feature = "testing")]
rt::derives!(MatcherStringView, base: MatcherBase<Ptr<string_view>, string_view>);

#[cfg(feature = "testing")]
impl MatcherStringView {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        MatcherBase::<Ptr<string_view>, string_view>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherBase::<Ptr<string_view>, string_view>::destroy_string_view(self); }
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringViewVtable {
    pub destroy: unsafe fn(*mut MatcherStringView),
    pub delete: unsafe fn(*mut MatcherStringView),
    pub describe_to: unsafe fn(*const MatcherStringView, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherStringView, *mut ostream),
}

#[cfg(feature = "testing")]
impl rt::Destroy for MatcherStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherStringView) { MatcherStringView::destroy(&*this) }
}

#[cfg(feature = "testing")]
pub static MATCHER_STRING_VIEW_VTABLE: rt::Const<(rt::VTable<MatcherStringViewVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MatcherStringViewVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<string_view>, string_view>).describe_to(Ptr::new(p1))
            },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherBase<Ptr<string_view>, string_view>).describe_negation_to(Ptr::new(p1))
            },
        },
    },));

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringViewBasicStringView {
    pub base: MatcherBase<string_view>,
}

#[cfg(feature = "testing")]
rt::derives!(MatcherStringViewBasicStringView, base: MatcherBase<string_view>);

#[cfg(feature = "testing")]
impl MatcherStringViewBasicStringView {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        <MatcherBase<string_view>>::assign_move(self, other.cast());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { <MatcherBase<string_view>>::destroy_string_view_basic_string_view(self); }
}

#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringViewBasicStringViewVtable {
    pub destroy: unsafe fn(*mut MatcherStringViewBasicStringView),
    pub delete: unsafe fn(*mut MatcherStringViewBasicStringView),
    pub describe_to: unsafe fn(*const MatcherStringViewBasicStringView, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherStringViewBasicStringView, *mut ostream),
}

#[cfg(feature = "testing")]
impl rt::Destroy for MatcherStringViewBasicStringView {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatcherStringViewBasicStringView) { MatcherStringViewBasicStringView::destroy(&*this) }
}

#[cfg(feature = "testing")]
pub static MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE: rt::Const<(
    rt::VTable<MatcherStringViewBasicStringViewVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherStringViewBasicStringViewVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut MatcherBase<string_view>).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherBase<string_view>).describe_negation_to(Ptr::new(p1))
        },
    },
},));

pub trait NewCopy: Sized {
    unsafe fn new_copy(other: Ptr<Self>) -> Self;
}

pub trait NewMove: Sized {
    unsafe fn new_move(other: Ptr<Self>) -> Self;
}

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcher<Impl> {
    pub impl_: Impl,
}

impl<Impl: Copy> PolymorphicMatcher<Impl> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        Impl: NewMove,
    {
        Self { impl_: <Impl as NewMove>::new_move(other.impl_.p()) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        Impl: NewCopy,
    {
        Self { impl_: <Impl as NewCopy>::new_copy(other.impl_.p()) }
    }

    #[inline]
    pub unsafe fn new(an_impl: Ptr<Impl>) -> Self
    where
        Impl: NewCopy,
    {
        Self { impl_: <Impl as NewCopy>::new_copy(an_impl) }
    }

    #[inline]
    pub unsafe fn new_2(an_impl: Impl) -> Self { Self { impl_: an_impl } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher_string(&self, ret: Ptr<MatcherString>)
    where
        PolymorphicMatcherMonomorphicImpl<Impl, Ptr<string>>: New<Impl>,
    {
        ret.construct(
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImpl<Impl, Ptr<string>>>())
                    .cast::<PolymorphicMatcherMonomorphicImpl<Impl, Ptr<string>>>(),
                <PolymorphicMatcherMonomorphicImpl<Impl, Ptr<string>> as New<Impl>>::new(self.impl_.p()),
            )
            .cast(),
        );
    }

    #[inline]
    pub unsafe fn to_matcher<T: Copy, U: Copy>(&self, ret: Ptr<Matcher<T, U>>)
    where
        Matcher<T, U>: ConstructWithImplI8<U>,
        PolymorphicMatcherMonomorphicImpl<Impl, Ptr<U>>: NewGcConfig<Impl>,
    {
        <Matcher<T, U> as ConstructWithImplI8<U>>::construct(
            &ret,
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImpl<Impl, Ptr<U>>>())
                    .cast::<PolymorphicMatcherMonomorphicImpl<Impl, Ptr<U>>>(),
                <PolymorphicMatcherMonomorphicImpl<Impl, Ptr<U>> as NewGcConfig<Impl>>::new(self.impl_.p()),
            )
            .cast(),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher_2<T: Copy>(&self, ret: Ptr<Matcher<Ptr<T>, T>>)
    where
        Matcher<Ptr<T>, T>: ConstructMatcherInterface<T>,
        PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>>: NewIsEmptyMatcher<Impl>,
    {
        <Matcher<Ptr<T>, T> as ConstructMatcherInterface<T>>::construct(
            &ret,
            rt::new_at(
                rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>>>())
                    .cast::<PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>>>(),
                <PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>> as NewIsEmptyMatcher<Impl>>::new(self.impl_),
            )
            .cast(),
        );
    }
}

impl<Impl: Copy> NewWithZone<Ptr<PolymorphicMatcher<Impl>>, false, (), (), (), false> for PolymorphicMatcher<Impl>
where
    Impl: NewMove,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<PolymorphicMatcher<Impl>>) -> Self { PolymorphicMatcher::<Impl>::new_move(other) }
}

#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcher<EndsWithMatcher> as gmock_matchers::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcher<HasSubstrMatcher> as gmock_matchers::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcher<StartsWithMatcher> as gmock_matchers::Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcher<StrEqualityMatcher> as gmock_matchers::Destroy: destroy(&self) = Self::destroy);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcherMonomorphicImpl<Impl, T> {
    pub base: MatcherInterface<T>,
    pub impl_: Impl,
    pub _of: PhantomData<T>,
}

rt::derives!([Impl: Copy, T: Copy] PolymorphicMatcherMonomorphicImpl<Impl, T>, base: MatcherInterface<T>);

impl<T: Copy> PolymorphicMatcherMonomorphicImpl<IsNullMatcher, Ptr<T>> {
    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.impl_.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.impl_.describe_negation_to(os); }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool
    where
        IsNullMatcher: MatchAndExplainWithValue<T>,
    {
        <IsNullMatcher as MatchAndExplainWithValue<T>>::match_and_explain(&self.impl_, *x, listener)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcherMonomorphicImplVtable<Impl, T = basic_string<i8, CharTraitsI8, BasicStringShortI8>> {
    pub destroy: unsafe fn(*mut PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>>),
    pub delete: unsafe fn(*mut PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>>),
    pub describe_to: unsafe fn(*const PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>>, *const T, *mut MatchResultListener) -> bool,
}

impl<Impl: Copy, T: Copy> PolymorphicMatcherMonomorphicImpl<Impl, Ptr<T>> {
    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Ptr<T>>::destroy(self); }
}

pub trait ConstructWithImplI8<T>: Sized {
    unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<T>>>);
}

pub trait New<Impl>: Sized {
    unsafe fn new(impl_: Ptr<Impl>) -> Self;
}

pub trait NewGcConfig<Impl>: Sized {
    unsafe fn new(impl_: Ptr<Impl>) -> Self;
}

pub trait NewIsEmptyMatcher<Impl>: Sized {
    unsafe fn new(impl_: Impl) -> Self;
}

#[cfg(feature = "unittests")]
impl<Impl: Copy> ToMatcher<MatcherString, Ptr<string>> for PolymorphicMatcher<Impl>
where
    PolymorphicMatcherMonomorphicImpl<Impl, Ptr<string>>: New<Impl>,
{
    #[inline(always)]
    unsafe fn to_matcher(&self, ret: Ptr<MatcherString>) { PolymorphicMatcher::<Impl>::to_matcher_string(self, ret) }
}

#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcher<FieldMatcher> as ToMatcher<Matcher<GCConfig>, GCConfig>: to_matcher(&self, ret: Ptr<Matcher<GCConfig>>) = Self::to_matcher::<GCConfig, GCConfig>);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcher<StrEqualityMatcher> as ToMatcher<Matcher<Ptr<Ptr<i8>>, Ptr<i8>>, Ptr<Ptr<i8>>>: to_matcher(&self, ret: Ptr<Matcher<Ptr<Ptr<i8>>, Ptr<i8>>>) = Self::to_matcher::<Ptr<Ptr<i8>>, Ptr<i8>>);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcher<IsEmptyMatcher> as ToMatcher<Matcher<Ptr<UnorderedSetString>, UnorderedSetString>, Ptr<UnorderedSetString>>: to_matcher(&self, ret: Ptr<Matcher<Ptr<UnorderedSetString>, UnorderedSetString>>) = Self::to_matcher_2::<UnorderedSetString>);

#[cfg(feature = "unittests")]
impl<T: Copy> ToMatcher<Matcher<Ptr<T>, T>, Ptr<T>> for PolymorphicMatcher<IsNullMatcher>
where
    Matcher<Ptr<T>, T>: ConstructMatcherInterface<T>,
    PolymorphicMatcherMonomorphicImpl<IsNullMatcher, Ptr<T>>: NewIsEmptyMatcher<IsNullMatcher>,
{
    #[inline(always)]
    unsafe fn to_matcher(&self, ret: Ptr<Matcher<Ptr<T>, T>>) {
        PolymorphicMatcher::<IsNullMatcher>::to_matcher_2::<T>(self, ret)
    }
}

pub type PolymorphicMatcherMonomorphicImplTask =
    PolymorphicMatcherMonomorphicImpl<IsNullMatcher, Ptr<unique_ptr<Task, default_delete<Task>>>>;

pub type MonomorphicImplVtable =
    PolymorphicMatcherMonomorphicImplVtable<IsNullMatcher, unique_ptr<Task, default_delete<Task>>>;

#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<EndsWithMatcher, Ptr<string>> as New<EndsWithMatcher>: new(impl_: Ptr<EndsWithMatcher>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<FieldMatcher, Ptr<GCConfig>> as NewGcConfig<FieldMatcher>: new(impl_: Ptr<FieldMatcher>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<HasSubstrMatcher, Ptr<string>> as New<HasSubstrMatcher>: new(impl_: Ptr<HasSubstrMatcher>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, Ptr<UnorderedSetString>> as NewIsEmptyMatcher<IsEmptyMatcher>: new(impl_: IsEmptyMatcher) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImplTask as NewIsEmptyMatcher<IsNullMatcher>: new(impl_: IsNullMatcher) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<IsNullMatcher, Ptr<Ptr<Node>>> as NewIsEmptyMatcher<IsNullMatcher>: new(impl_: IsNullMatcher) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<MatchesRegexMatcher, Ptr<string>> as New<MatchesRegexMatcher>: new(impl_: Ptr<MatchesRegexMatcher>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<StartsWithMatcher, Ptr<string>> as New<StartsWithMatcher>: new(impl_: Ptr<StartsWithMatcher>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, Ptr<Ptr<i8>>> as NewGcConfig<StrEqualityMatcher>: new(impl_: Ptr<StrEqualityMatcher>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<FieldMatcher, Ptr<GCConfig>> as DescribeTo<()>: describe_to(&self, os: Ptr<ostream>) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, Ptr<UnorderedSetString>> as DescribeTo<()>: describe_to(&self, os: Ptr<ostream>) = Self::describe_to);

impl<T: Copy> DescribeTo<()> for PolymorphicMatcherMonomorphicImpl<IsNullMatcher, Ptr<T>> {
    #[inline(always)]
    unsafe fn describe_to(&self, os: Ptr<ostream>) {
        PolymorphicMatcherMonomorphicImpl::<IsNullMatcher, Ptr<T>>::describe_to(self, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, Ptr<Ptr<i8>>> as DescribeTo<()>: describe_to(&self, os: Ptr<ostream>) = Self::describe_to);

pub trait MatchAndExplainWithValue<Pointer>: Sized {
    unsafe fn match_and_explain(&self, p: Pointer, p2: Ptr<MatchResultListener>) -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<FieldMatcher, Ptr<GCConfig>> as MatchAndExplain<Ptr<GCConfig>>: match_and_explain(&self, x: Ptr<GCConfig>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<IsEmptyMatcher, Ptr<UnorderedSetString>> as MatchAndExplain<Ptr<UnorderedSetString>>: match_and_explain(&self, x: Ptr<UnorderedSetString>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);

impl<T: Copy> MatchAndExplain<Ptr<T>> for PolymorphicMatcherMonomorphicImpl<IsNullMatcher, Ptr<T>>
where
    IsNullMatcher: MatchAndExplainWithValue<T>,
{
    #[inline(always)]
    unsafe fn match_and_explain(&self, x: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool {
        PolymorphicMatcherMonomorphicImpl::<IsNullMatcher, Ptr<T>>::match_and_explain(self, x, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(PolymorphicMatcherMonomorphicImpl<StrEqualityMatcher, Ptr<Ptr<i8>>> as MatchAndExplain<Ptr<Ptr<i8>>>: match_and_explain(&self, x: Ptr<Ptr<i8>>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);

pub trait ConstructWithImpl<A0>: Sized {
    unsafe fn construct(&self, impl_: Ptr<MatcherInterface<A0>>);
}

/// Creates a matcher from its implementation.
/// DEPRECATED: Especially in the generic code, prefer:
///   Matcher<T>(new MyMatcherImpl<const T&>(...));
///
/// make_matcher may create a Matcher that accepts its argument by value, which
/// leads to unnecessary copies & lack of support for non-copyable types.
#[inline]
pub unsafe fn make_matcher<T: Copy>(ret: Ptr<Matcher<T>>, impl_: Ptr<MatcherInterface<T>>)
where
    Matcher<T>: ConstructWithImpl<T>,
{
    <Matcher<T> as ConstructWithImpl<T>>::construct(&ret, impl_);
}

/// Creates a polymorphic matcher from its implementation.  This is
/// easier to use than the PolymorphicMatcher<Impl> constructor as it
/// doesn't require you to explicitly write the template argument, e.g.
///
///   make_polymorphic_matcher(foo);
/// vs
///   PolymorphicMatcher<TypeOfFoo>(foo);
#[inline]
pub unsafe fn make_polymorphic_matcher<Impl: Copy>(ret: Ptr<PolymorphicMatcher<Impl>>, impl_: Ptr<Impl>)
where
    Impl: NewCopy,
{
    *ret.m() = PolymorphicMatcher::<Impl>::new(impl_);
}

#[inline]
pub unsafe fn make_polymorphic_matcher_2<Impl: Copy>(impl_: Impl) -> PolymorphicMatcher<Impl> {
    PolymorphicMatcher::new_2(impl_)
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

impl<Rhs: Copy> ComparisonBase<Rhs> {
    #[inline]
    pub unsafe fn new(rhs: Rhs) -> Self { Self { rhs } }

    #[inline]
    pub unsafe fn match_and_explain<Lhs: Copy, T: Copy>(&self, lhs: T, p2: Ptr<ostream>) -> bool
    where
        EqualToVoid: Call<T, Rhs, Ptr<Lhs>, Ptr<Rhs>>,
    {
        <EqualToVoid as Call<T, Rhs, Ptr<Lhs>, Ptr<Rhs>>>::call(&rt::zeroed!(EqualToVoid), lhs, self.rhs)
    }

    #[inline]
    pub unsafe fn match_and_explain_2<Lhs: Copy, T: Copy>(&self, lhs: T, p2: Ptr<ostream>) -> bool
    where
        EqualToVoid: Call<T, Ptr<Rhs>, Ptr<Lhs>, Ptr<Rhs>>,
    {
        <EqualToVoid as Call<T, Ptr<Rhs>, Ptr<Lhs>, Ptr<Rhs>>>::call(&rt::zeroed!(EqualToVoid), lhs, self.rhs.p())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>)
    where
        UniversalPrinter: Print<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".p());
        universal_print::<_, UniversalPrinter>(self.rhs, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_to_ostream_2(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".p());
        universal_print_3(self.rhs.p(), os);
    }

    #[inline]
    pub unsafe fn describe_to_ostream(&self, os: Ptr<ostream>)
    where
        ostream: Shl<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".p());
        universal_print_2(self.rhs, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>)
    where
        UniversalPrinter: Print<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".p());
        universal_print::<_, UniversalPrinter>(self.rhs, os);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn describe_negation_to_ostream_2(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".p());
        universal_print_3(self.rhs.p(), os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_ostream(&self, os: Ptr<ostream>)
    where
        ostream: Shl<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".p());
        universal_print_2(self.rhs, os);
    }
}

impl<T: Copy> ComparisonBase<Ptr<T>> {
    #[inline]
    pub unsafe fn describe_to_ostream_3(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<Ptr<T>>::desc()), c" ".p());
        universal_print_ptr(self.rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_ostream_3(&self, os: Ptr<ostream>) {
        print_str(print_str(os, EqMatcher::<Ptr<T>>::negated_desc()), c" ".p());
        universal_print_ptr(self.rhs, os);
    }
}

pub trait Call<T, U, _T1, _T2>: Sized {
    unsafe fn call(&self, __t: T, __u: U) -> bool;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqMatcher<Rhs> {
    pub base: ComparisonBase<Rhs>,
}

rt::derives!([Rhs: Copy] EqMatcher<Rhs>, base: ComparisonBase<Rhs>);

#[cfg(feature = "testing")]
rt::forward!(EqMatcher<string> as NewWithZone<Ptr<EqMatcher<string>>, false, (), (), (), false>: new(other: Ptr<EqMatcher<string>>) -> Self = Self::new_move);

impl<Rhs: Copy> EqMatcher<Rhs> {
    #[inline]
    pub unsafe fn new(rhs: Rhs) -> Self { Self { base: ComparisonBase::new(rhs) } }

    #[inline]
    pub unsafe fn desc() -> Ptr<i8> { c"is equal to".p() }

    #[inline]
    pub unsafe fn negated_desc() -> Ptr<i8> { c"isn't equal to".p() }
}

#[cfg(feature = "unittests")]
rt::forward!(EqMatcher<Ptr<rt::c_void>> as NewWithRhs<Ptr<rt::c_void>>: new(rhs: Ptr<Ptr<rt::c_void>>) -> Self = Self::from_ptrrtcvoid);
#[cfg(feature = "unittests")]
rt::forward!(EqMatcher<FieldAccess> as NewWithRhs<FieldAccess>: new(rhs: Ptr<FieldAccess>) -> Self = Self::from_field_access);

/// Implements polymorphic matchers MatchesRegex(regex) and
/// contains_regex(regex), which can be used as a Matcher<T> as long as
/// T can be converted to a string.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchesRegexMatcher {
    pub regex: shared_ptr<RE>,
    pub full_match: bool,
}

#[cfg(feature = "unittests")]
impl MatchesRegexMatcher {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { regex: shared_ptr::new_copy(other.regex), full_match: other.full_match }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.regex.destroy(); }
}

#[cfg(feature = "unittests")]
rt::forward!(MatchesRegexMatcher as NewCopy: new_copy(other: Ptr<MatchesRegexMatcher>) -> Self = Self::new_copy);

#[cfg(feature = "unittests")]
impl MatchesRegexMatcher {
    #[inline]
    pub unsafe fn new(regex: Ptr<RE>, full_match: bool) -> Self {
        Self { regex: shared_ptr::with_ptr::<shared_ptr_shared_ptr_default_delete<RE, RE>>(regex), full_match }
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(
            print_str(os, if self.full_match { c"matches".p() } else { c"contains".p() }),
            c" regular expression ".p(),
        );
        UniversalPrinter::print_string(
            Ptr::to(&mut rt::scoped(string::with_value(self.regex.pattern(), rt::zeroed!(allocator<i8>))).0),
            os,
        );
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        print_str(
            print_str(print_str(os, c"doesn't ".p()), if self.full_match { c"match".p() } else { c"contain".p() }),
            c" regular expression ".p(),
        );
        UniversalPrinter::print_string(
            Ptr::to(&mut rt::scoped(string::with_value(self.regex.pattern(), rt::zeroed!(allocator<i8>))).0),
            os,
        );
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for MatchesRegexMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatchesRegexMatcher) { MatchesRegexMatcher::destroy(&*this) }
}

/// Matches a string that contains regular expression 'regex'.
/// The matcher takes ownership of 'regex'.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn contains_regex(regex: Ptr<RE>) -> PolymorphicMatcher<MatchesRegexMatcher> {
    gtest_matchers::make_polymorphic_matcher(Ptr::to(&mut rt::scoped(MatchesRegexMatcher::new(regex, false)).0))
}

pub trait NewWithRhs<Rhs>: Sized {
    unsafe fn new(rhs: Ptr<Rhs>) -> Self;
}

/// Creates a polymorphic matcher that matches anything equal to x.
/// Note: if the parameter of Eq() were declared as const T&, Eq("foo")
/// wouldn't compile.
#[inline]
pub unsafe fn eq<T: Copy>(x: T) -> EqMatcher<T> { EqMatcher::new(x) }

#[inline]
pub unsafe fn eq_2<T: Copy>(x: T) -> EqMatcher<T>
where
    EqMatcher<T>: NewWithRhs<T>,
{
    <EqMatcher<T> as NewWithRhs<T>>::new(x.p())
}

#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<EmbedderStackState>, EmbedderStackState> as ConstructWithValueAndValue<EmbedderStackState>: construct(&self, value: EmbedderStackState) = Self::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<f64>, f64> as ConstructWithValueAndValue<f64>: construct(&self, value: f64) = Self::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<i32>, i32> as ConstructWithValueAndValue<i32>: construct(&self, value: i32) = Self::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(MatcherUseCounterFeature as ConstructWithValueAndValue<pair<UseCounterFeature, i32>>: construct(&self, value: pair<UseCounterFeature, i32>) = Self::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<u8>, u8> as ConstructWithValueAndValue<u8>: construct(&self, value: u8) = Self::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<u16>, u16> as ConstructWithValueAndValue<u16>: construct(&self, value: u16) = Self::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>> as ConstructWithValueAndValue<Ptr<BasicBlock>>: construct(&self, value: Ptr<BasicBlock>) = Self::construct_from_value);
#[cfg(feature = "unittests")]
rt::forward!(Matcher<Ptr<Ptr<Node>>, Ptr<Node>> as ConstructWithValueAndValue<Ptr<Node>>: construct(&self, value: Ptr<Node>) = Self::construct_from_value);
