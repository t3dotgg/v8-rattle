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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser;
use crate::include::v8_object;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::ostream;
use crate::lib::atomic::{AtomicBaseTrue, AtomicI32, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELAXED};
use crate::lib::functional::EqualToVoid;
use crate::lib::memory::{
    ConstUniquePtr, UniquePtrIdleTask, UniquePtrTask, allocator, shared_ptr, shared_ptr_shared_ptr_default_delete,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{
    TupleStringEqMatcherPtrString, TupleStringEqMatcherPtrStringView, TupleStringEqMatcherPtrStringView_2,
    TupleStringEqMatcherPtrString_2, get_move, make_tuple, tuple, tuple_2, tuple_3, tuple_5,
};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorI32Allocator, VectorStringAllocator, VectorU16Allocator, VectorWasmType};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::external_reference::{Eq, ExternalReference};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT, Word32T};
use crate::src::compiler::common_operator::IfValueParameters;
use crate::src::compiler::js_operator::ContextAccess;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{StackSlotRepresentation, StoreRepresentation};
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, NumberOperationHint, ObjectAccess};
use crate::src::handles::handles::{Handle, PrintArrayType};
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::{BitMask, BitMaskUsize};
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, ConstructCopy, ConstructMove, IsNullMatcher, ToNodePtrMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    PrintTo, UniversalPrinter, universal_print, universal_print_2, universal_print_3, universal_print_ptr,
    universal_print_string,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    GTestLog, GTestLogSeverity, RE, gtest_check_, gtest_check__2,
};
use crate::third_party::googletest::src::googletest::src::gtest::is_true;
use crate::third_party::inspector_protocol::crdtp::status::Status;
#[cfg(feature = "unittests")]
use crate::lib::map::MapI32UseCounterFeature;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleF64Task, TupleFn, TupleNodePtrNodeNode_3, TupleNodePtrNodeU32, TupleObjectLocal, TupleSharedArrayBufferLocal,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    EndsWithMatcher, HasSubstrMatcher, StartsWithMatcher,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MATCHER_BASE_F64_2_VTABLE, MATCHER_BASE_ISOLATE_PTR_VTABLE, MATCHER_BASE_NODE_PTR_2_VTABLE,
    MATCHER_BASE_NODE_PTR_VTABLE, MATCHER_ISOLATE_PTR_VTABLE, MATCHER_NODE_PTR_2_VTABLE, MATCHER_NODE_PTR_VTABLE,
    V_TABLE_ANYTHING_MATCHER_GC_CONFIG, V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR, V_TABLE_ANYTHING_MATCHER_NODE_PTR,
    V_TABLE_CONTEXT_T_NODE_EQ_MATCHER_VALUE_POLICY, V_TABLE_F32_EQ_MATCHER_VALUE_POLICY,
    V_TABLE_F32_MATCHER_INTERFACE_PTR_VALUE_POLICY, V_TABLE_F64_EQ_MATCHER_VALUE_POLICY,
    V_TABLE_F64_EQ_MATCHER_VALUE_POLICY_2, V_TABLE_F64_MATCHER_INTERFACE_PTR_VALUE_POLICY,
    V_TABLE_F64_MATCHER_INTERFACE_PTR_VALUE_POLICY_2, V_TABLE_F64_MATCHER_INTERFACE_PTR_VALUE_POLICY_3,
    V_TABLE_GC_CONFIG, V_TABLE_HEAP_OBJECT_T_NODE_EQ_MATCHER_VALUE_POLICY, V_TABLE_I32_EQ_MATCHER_VALUE_POLICY_2,
    V_TABLE_I32_MATCHER_INTERFACE_PTR_VALUE_POLICY, V_TABLE_INT_PTR_T_T_NODE_EQ_MATCHER_VALUE_POLICY, V_TABLE_ISOLATE,
    V_TABLE_MUTRTCVOID, V_TABLE_NODE_PTR_EQ_MATCHER_VALUE_POLICY, V_TABLE_NODE_PTR_EQ_MATCHER_VALUE_POLICY_2,
    V_TABLE_NODE_PTR_MATCHER_INTERFACE_PTR_VALUE_POLICY, V_TABLE_NODE_PTR_MATCHER_INTERFACE_PTR_VALUE_POLICY_2,
    V_TABLE_NODE_PTR_MATCHER_INTERFACE_PTR_VALUE_POLICY_3, V_TABLE_OBJECT_T_NODE_EQ_MATCHER_VALUE_POLICY, V_TABLE_STR,
    V_TABLE_STRING_MATCHER_INTERFACE_PTR_VALUE_POLICY, V_TABLE_TRY_ABORT_RESULT_EQ_MATCHER_VALUE_POLICY,
    V_TABLE_TRY_ABORT_RESULT_MATCHER_INTERFACE_PTR_VALUE_POLICY, V_TABLE_UINT32_T_T_NODE_EQ_MATCHER_VALUE_POLICY,
    V_TABLE_WORD32_T,
};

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
    pub stream: *mut basic_ostream,
}

impl MatchResultListener {
    /// Creates a listener object with the given underlying ostream.  The
    /// listener does not own the ostream, and does not dereference it
    /// in the constructor or destructor.
    #[inline]
    pub unsafe fn new(os: *mut basic_ostream) -> Self {
        Self { vptr: &raw const MATCH_RESULT_LISTENER_VTABLE.0.0.slots as *const rt::Table, stream: os }
    }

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
    pub unsafe fn shl_2<T: Copy, U: Copy>(this: *mut Self, x: *const T) -> *mut Self
    where
        *mut basic_ostream: PrintArrayType<T, U>,
    {
        if !(*this).stream.is_null() {
            <*mut basic_ostream as PrintArrayType<T, U>>::print_array_type((*this).stream, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn shl<T: Copy>(this: *mut Self, x: *const T) -> *mut Self
    where
        basic_ostream: ostream::Shl<T>,
    {
        if !(*this).stream.is_null() {
            <basic_ostream as ostream::Shl<T>>::shl((*this).stream, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_3<T: Copy>(this: *mut Self, x: *const T) -> *mut Self
    where
        *mut basic_ostream: PrintOpcode<*const T>,
    {
        if !(*this).stream.is_null() {
            <*mut basic_ostream as PrintOpcode<*const T>>::print_opcode((*this).stream, x);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_4<T: Copy>(this: *mut Self, x: *const T) -> *mut Self
    where
        *mut basic_ostream: PrintOpcode<T>,
    {
        if !(*this).stream.is_null() {
            <*mut basic_ostream as PrintOpcode<T>>::print_opcode((*this).stream, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn shl_string(this: *mut Self, x: *const basic_string<i8>) -> *mut Self {
        if !(*this).stream.is_null() {
            print_string((*this).stream, x);
        }
        this
    }

    /// Returns the underlying ostream.
    #[inline]
    pub unsafe fn stream(this: *mut Self) -> *mut basic_ostream { (*this).stream }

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

pub trait Shl<T>: Sized {
    unsafe fn shl(this: *mut MatchResultListener, x: *const T) -> *mut MatchResultListener;
}

impl Shl<*const i8> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const *const i8) -> *mut Self {
        MatchResultListener::shl_2::<*const i8, CharTraitsI8>(this, x)
    }
}

impl Shl<Handle<HeapObject>> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const Handle<HeapObject>) -> *mut Self {
        MatchResultListener::shl_2::<Handle<HeapObject>, HeapObject>(this, x)
    }
}

#[cfg(feature = "unittests")]
impl Shl<*const CallDescriptor> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const *const CallDescriptor) -> *mut Self {
        MatchResultListener::shl_call_descriptor(this, x)
    }
}

impl Shl<f64> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const f64) -> *mut Self { MatchResultListener::shl::<f64>(this, x) }
}

impl Shl<f32> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const f32) -> *mut Self { MatchResultListener::shl::<f32>(this, x) }
}

impl Shl<i32> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const i32) -> *mut Self { MatchResultListener::shl::<i32>(this, x) }
}

impl Shl<isize> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const isize) -> *mut Self { MatchResultListener::shl::<isize>(this, x) }
}

impl Shl<usize> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const usize) -> *mut Self { MatchResultListener::shl::<usize>(this, x) }
}

impl Shl<Message> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const Message) -> *mut Self { MatchResultListener::shl_3::<Message>(this, x) }
}

impl Shl<ContextAccess> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const ContextAccess) -> *mut Self {
        MatchResultListener::shl_3::<ContextAccess>(this, x)
    }
}

impl Shl<ElementAccess> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const ElementAccess) -> *mut Self {
        MatchResultListener::shl_3::<ElementAccess>(this, x)
    }
}

impl Shl<FieldAccess> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const FieldAccess) -> *mut Self {
        MatchResultListener::shl_3::<FieldAccess>(this, x)
    }
}

impl Shl<IfValueParameters> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const IfValueParameters) -> *mut Self {
        MatchResultListener::shl_3::<IfValueParameters>(this, x)
    }
}

impl Shl<ObjectAccess> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const ObjectAccess) -> *mut Self {
        MatchResultListener::shl_3::<ObjectAccess>(this, x)
    }
}

impl Shl<ExternalReference> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const ExternalReference) -> *mut Self {
        MatchResultListener::shl_4::<ExternalReference>(this, x)
    }
}

impl Shl<MachineRepresentation> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const MachineRepresentation) -> *mut Self {
        MatchResultListener::shl_4::<MachineRepresentation>(this, x)
    }
}

impl Shl<MachineType> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const MachineType) -> *mut Self {
        MatchResultListener::shl_4::<MachineType>(this, x)
    }
}

impl Shl<NumberOperationHint> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const NumberOperationHint) -> *mut Self {
        MatchResultListener::shl_4::<NumberOperationHint>(this, x)
    }
}

impl Shl<StackSlotRepresentation> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const StackSlotRepresentation) -> *mut Self {
        MatchResultListener::shl_4::<StackSlotRepresentation>(this, x)
    }
}

impl Shl<StoreRepresentation> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const StoreRepresentation) -> *mut Self {
        MatchResultListener::shl_4::<StoreRepresentation>(this, x)
    }
}

#[cfg(feature = "unittests")]
impl Shl<*mut Node> for MatchResultListener {
    #[inline(always)]
    unsafe fn shl(this: *mut Self, x: *const *mut Node) -> *mut Self { MatchResultListener::shl_node(this, x) }
}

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
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const MATCHER_DESCRIBER_INTERFACE_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    /// Describes the negation of this matcher to an ostream.  For
    /// example, if the description of this matcher is "is greater than
    /// 7", the negated description could be "is not greater than 7".
    /// You are not required to override this when implementing
    /// MatcherInterface, but it is highly advised so that your matcher
    /// can produce good error messages.
    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"not (".as_ptr());
        ((**(this as *const *const MatcherDescriberInterfaceVtable)).describe_to)(this, os);
        print_str(os, c")".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherDescriberInterfaceVtable {
    pub destroy: unsafe fn(*mut MatcherDescriberInterface),
    pub delete: unsafe fn(*mut MatcherDescriberInterface),
    pub describe_to: unsafe fn(*const MatcherDescriberInterface, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const MatcherDescriberInterface, *mut basic_ostream),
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

/// The implementation of a matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherInterfaceVtable<T> {
    pub base: MatcherDescriberInterface,
    pub _of: std::marker::PhantomData<T>,
}

pub type MatcherInterfaceI32 = MatcherInterfaceVtable<*const span<i32, *const i32>>;

pub type MatcherInterfaceU32 = MatcherInterfaceVtable<*const BitMask<u32, 16>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherInterfaceVtable_2<T> {
    pub destroy: unsafe fn(*mut MatcherInterfaceVtable<T>),
    pub delete: unsafe fn(*mut MatcherInterfaceVtable<T>),
    pub describe_to: unsafe fn(*const MatcherInterfaceVtable<T>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const MatcherInterfaceVtable<T>, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const MatcherInterfaceVtable<T>, T, *mut MatchResultListener) -> bool,
}

pub type MatcherInterfaceVtableI32 = MatcherInterfaceVtable_2<*const span<i32, *const i32>>;

pub type MatcherInterfaceVtableU32 = MatcherInterfaceVtable_2<*const BitMask<u32, 16>>;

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
        let mut this = Self { base: MatchResultListener::new(std::ptr::null_mut::<basic_ostream>()) };
        this.base.vptr = &raw const DUMMY_MATCH_RESULT_LISTENER_VTABLE.0.0.slots as *const rt::Table;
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
    pub ref_: AtomicI32,
}

impl SharedPayloadBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { ref_: AtomicI32::from_d(1) } }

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

pub type SharedPayloadI8 = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const *mut i8>>>;

impl<T: Copy> SharedPayload<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        <T as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).value);
    }
}

pub type SharedPayloadGCConfig = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const GCConfig>>>;

pub type SharedPayloadF64 = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const f64>>>;

pub type SharedPayloadF32 = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const f32>>>;

pub type SharedPayloadI32MatcherInterfaceUniquePtr = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const i32>>>;

#[cfg(feature = "unittests")]
pub type SharedPayloadUseCounterFeature =
    SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const MapI32UseCounterFeature>>>;

pub type SharedPayloadTask = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const UniquePtrTask>>>;

pub type SharedPayloadStringUnorderedSetMatcherInterfaceUniquePtr =
    SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const UnorderedSetString>>>;

pub type SharedPayloadI32VectorMatcherInterfaceUniquePtr =
    SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const VectorI32Allocator>>>;

pub type SharedPayloadStringVectorMatcherInterfaceUniquePtr =
    SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const VectorStringAllocator>>>;

pub type SharedPayloadU8 = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const VectorWasmType>>>;

pub type SharedPayloadU16 = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const VectorU16Allocator>>>;

pub type SharedPayloadTryAbortResult = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const TryAbortResult>>>;

pub type SharedPayloadBasicBlock = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const BasicBlock>>>;

pub type SharedPayloadNodeInputs = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const NodeInputs>>>;

pub type SharedPayloadNodeUses = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const NodeUses>>>;

pub type SharedPayloadUsize = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const BitMaskUsize>>>;

pub type SharedPayloadStatus = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const Status>>>;

pub type SharedPayloadF64_2 = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<f64>>>;

pub type SharedPayloadNode = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*mut Node>>>;

pub type SharedPayloadNode_2 = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<*const *mut Node>>>;

pub type SharedPayloadStatus_2 = SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<Status>>>;

pub type SharedPayloadStringEqMatcher = SharedPayload<EqMatcher<basic_string<i8>>>;

impl<T: Copy> SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(v: *mut ConstUniquePtr<MatcherInterfaceVtable<T>>) -> Self {
        Self { base: SharedPayloadBase::new(), value: ConstUniquePtr::<MatcherInterfaceVtable<T>>::new_move(v) }
    }
}

impl SharedPayloadStringEqMatcher {
    #[inline]
    pub unsafe fn construct_from_move(this: *mut Self, v: *mut EqMatcher<basic_string<i8>>) {
        *(this as *mut SharedPayloadBase) = SharedPayloadBase::new();
        EqMatcher::<basic_string<i8>>::construct_move(&raw mut (*this).value, v);
    }

    #[inline]
    pub unsafe fn destroy_with_shared(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::destroy(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

pub trait Construct_6<T>: Sized {
    unsafe fn construct(this: *mut SharedPayloadStringEqMatcher, v: T);
}

#[cfg(feature = "unittests")]
impl Construct_6<*const EqMatcher<basic_string<i8>>> for SharedPayloadStringEqMatcher {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, v: *const EqMatcher<basic_string<i8>>) {
        SharedPayloadStringEqMatcher::construct(this, v)
    }
}

impl Construct_6<*mut EqMatcher<basic_string<i8>>> for SharedPayloadStringEqMatcher {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, v: *mut EqMatcher<basic_string<i8>>) {
        SharedPayloadStringEqMatcher::construct_from_move(this, v)
    }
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

pub type MatcherBaseI32Span_2 = MatcherBase<*const span<i32>, span<i32>>;

pub type MatcherBaseString = MatcherBase<*const basic_string<i8>, basic_string<i8>>;

pub type MatcherBaseStringView =
    MatcherBase<*const basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>;

pub type MatcherBaseEmbedderStackState = MatcherBase<*const tuple<EmbedderStackState>, tuple<EmbedderStackState>>;

pub type MatcherBaseGCConfig = MatcherBase<*const tuple<GCConfig>, tuple<GCConfig>>;

pub type MatcherBaseF64 = MatcherBase<*const tuple<f64>, tuple<f64>>;

pub type MatcherBaseIdleTask = MatcherBase<
    *const tuple_2<UniquePtrIdleTask, *const SourceLocation>,
    tuple_2<UniquePtrIdleTask, *const SourceLocation>,
>;

pub type MatcherBaseTask =
    MatcherBase<*const tuple_2<UniquePtrTask, *const SourceLocation>, tuple_2<UniquePtrTask, *const SourceLocation>>;

pub type MatcherBaseUsize = MatcherBase<*const tuple<usize>, tuple<usize>>;

pub type MatcherBaseIsolate = MatcherBase<*const tuple_2<*mut Isolate, u32>, tuple_2<*mut Isolate, u32>>;

pub type MatcherBaseIsolate_2 = MatcherBase<*const tuple<*mut Isolate>, tuple<*mut Isolate>>;

pub type MatcherBaseNodePtrTuple = MatcherBase<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherBaseNodePtrTuple_2 = MatcherBase<*const tuple<*mut Node>, tuple<*mut Node>>;

pub type MatcherBaseU32Array = MatcherBase<*const [u32; 4], [u32; 4]>;

pub type MatcherBaseValue = MatcherBase<*const Local<Value>, Local<Value>>;

pub type MatcherBaseI32Vector = MatcherBase<*const ConstVector<i32>, ConstVector<i32>>;

pub type MatcherBaseI32Vector_2 = MatcherBase<*const Vector<i32>, Vector<i32>>;

pub type MatcherBaseContext = MatcherBase<*const TNode<Context>, TNode<Context>>;

pub type MatcherBaseInt32T = MatcherBase<*const TNode<Int32T>, TNode<Int32T>>;

pub type MatcherBaseIntPtrT = MatcherBase<*const TNode<IntPtrT>, TNode<IntPtrT>>;

pub type MatcherBaseObject = MatcherBase<*const TNode<Object>, TNode<Object>>;

pub type MatcherBaseSmi = MatcherBase<*const TNode<Smi>, TNode<Smi>>;

pub type MatcherBaseUint32T = MatcherBase<*const TNode<Uint32T>, TNode<Uint32T>>;

pub type MatcherBaseUintPtrT = MatcherBase<*const TNode<UintPtrT>, TNode<UintPtrT>>;

pub type MatcherBaseBasicBlock = MatcherBase<*const ZoneVector<*mut BasicBlock>, ZoneVector<*mut BasicBlock>>;

pub type MatcherBaseNodePtrZoneVector = MatcherBase<*const ZoneVector<*mut Node>, ZoneVector<*mut Node>>;

pub type MatcherBaseU32BitMask = MatcherBase<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub type MatcherBaseStringViewBasicStringView = MatcherBase<basic_string_view<i8, CharTraitsI8>>;

pub type MatcherBaseFn = MatcherBase<FunctionRef<unsafe fn(usize) -> bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseVTable<T, U = T> {
    pub match_and_explain: Option<unsafe fn(*const MatcherBase<T, U>, *const U, *mut MatchResultListener) -> bool>,
    pub describe: Option<unsafe fn(*const MatcherBase<T, U>, *mut basic_ostream, bool)>,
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
    pub unsafe fn init_anything_matcher<U: Copy>(m: *mut MatcherBase<T, U>, impl_: AnythingMatcher) {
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

impl<T: Copy> MatcherBaseValuePolicyEqMatcher<T, EqMatcher<basic_string<i8>>> {
    #[inline]
    pub unsafe fn init<U: Copy, V: Copy>(m: *mut MatcherBase<T, U>, arg: V)
    where
        SharedPayloadStringEqMatcher: Construct_6<V>,
    {
        let p = rt::operator_new(size_of::<SharedPayloadStringEqMatcher>()) as *mut SharedPayloadStringEqMatcher;
        <SharedPayloadStringEqMatcher as Construct_6<V>>::construct(p, arg);
        *(*m).buffer.shared() = p as *mut SharedPayloadBase;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseValuePolicyMatcherInterfacePtr<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

impl<T: Copy, U: Copy> MatcherBaseValuePolicyMatcherInterfacePtr<T, *const MatcherInterfaceVtable<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get<V: Copy>(m: *const MatcherBase<T, V>) -> *const MatcherInterfaceVtable<U> {
        (*(*(*m).buffer.shared() as *mut SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<U>>>)).value.deref()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init<V: Copy>(m: *mut MatcherBase<T, V>, impl_: *const MatcherInterfaceVtable<U>)
    where
        ConstUniquePtr<MatcherInterfaceVtable<U>>: rt::Destroy,
    {
        *(*m).buffer.shared() = rt::new_at(
            rt::operator_new(size_of::<SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<U>>>>())
                as *mut SharedPayload<ConstUniquePtr<MatcherInterfaceVtable<U>>>,
            SharedPayload::<ConstUniquePtr<MatcherInterfaceVtable<U>>>::new(
                &mut rt::scoped(ConstUniquePtr::<MatcherInterfaceVtable<U>>::with_p(impl_)).0,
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

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::destroy_2(this);
        (*this).vtable = (*other).vtable;
        (*this).buffer = (*other).buffer;
        (*other).vtable = std::ptr::null::<MatcherBaseVTable<T, U>>();
        this
    }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> bool {
        !(*this).vtable.is_null() && !(*(*this).vtable).shared_destroy.is_none()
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

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self) {
        if Self::is_shared(this) && SharedPayloadBase::unref(*(*this).buffer.shared()) {
            rt::known((*(*this).vtable).shared_destroy)(*(*this).buffer.shared());
        }
    }

    #[inline]
    pub unsafe fn init<V: Copy, W: Copy>(this: *mut Self, m: *mut V)
    where
        Self: GetVTable<T, U, W>,
        W: Init<T, U, V>,
    {
        (*this).vtable = <Self as GetVTable<T, U, W>>::get_v_table(this);
        <W as Init<T, U, V>>::init(this, *m);
    }

    #[inline]
    pub unsafe fn init_2<V: Copy>(this: *mut Self, m: *const V)
    where
        Self: GetVTable<T, U, MatcherBaseValuePolicy<T, V>>,
        MatcherBaseValuePolicy<T, V>: Init<T, U, V>,
    {
        (*this).vtable = <Self as GetVTable<T, U, MatcherBaseValuePolicy<T, V>>>::get_v_table(this);
        <MatcherBaseValuePolicy<T, V> as Init<T, U, V>>::init(this, *m);
    }

    #[inline]
    pub unsafe fn init_eq_matcher<V: Copy, W: Copy, M: Copy>(this: *mut Self, m: V)
    where
        Self: GetVTable<T, U, MatcherBaseValuePolicyEqMatcher<T, EqMatcher<W>>>,
        MatcherBaseValuePolicyEqMatcher<T, EqMatcher<W>>: Init_3<T, U, V, M>,
    {
        (*this).vtable = <Self as GetVTable<T, U, MatcherBaseValuePolicyEqMatcher<T, EqMatcher<W>>>>::get_v_table(this);
        <MatcherBaseValuePolicyEqMatcher<T, EqMatcher<W>> as Init_3<T, U, V, M>>::init(this, m);
    }
}

impl MatcherBaseString {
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

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable: std::ptr::null::<MatcherBaseVTableString>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<*const basic_string<i8>>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_STRING_VTABLE.0.0.slots as *const rt::Table;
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
        this.base.vptr = &raw const MATCHER_BASE_STRING_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable = std::ptr::null::<MatcherBaseVTableString>();
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_string_string(
        m: *const Self,
        value: *const basic_string<i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<basic_string<i8>>::match_and_explain_string_string(
            MatcherBaseValuePolicyStringEqMatcherString::get::<basic_string<i8>>(m)
                as *const ComparisonBase<basic_string<i8>>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn describe_impl_string_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<basic_string<i8>>::describe_negation_to_string(
                MatcherBaseValuePolicyStringEqMatcherString::get::<basic_string<i8>>(m)
                    as *const ComparisonBase<basic_string<i8>>,
                os,
            );
        } else {
            ComparisonBase::<basic_string<i8>>::describe_to_string(
                MatcherBaseValuePolicyStringEqMatcherString::get::<basic_string<i8>>(m)
                    as *const ComparisonBase<basic_string<i8>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_string_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const EqMatcher<basic_string<i8>>>(&mut make_tuple::<
            *const Self,
            *const EqMatcher<basic_string<i8>>,
            TupleStringEqMatcherPtrString,
            *const Self,
            *const EqMatcher<basic_string<i8>>,
        >(
            m,
            MatcherBaseValuePolicyStringEqMatcherString::get::<basic_string<i8>>(m),
        )) as *const MatcherDescriberInterface
    }
}

impl MatcherBaseStringView {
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
            vtable: std::ptr::null::<MatcherBaseVTableStringView>(),
            buffer: rt::zeroed!(MatcherBaseBufferStringView),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_STRING_VIEW_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_string_view(this: *mut Self, m: *mut EqMatcher<basic_string<i8>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VIEW_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableStringView>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferStringView);
        // NOLINT
        Self::init_eq_matcher::<*mut EqMatcher<basic_string<i8>>, basic_string<i8>, EqMatcher<basic_string<i8>>>(
            this, m,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VIEW_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_string(
        p0: *const Self,
        p1: *const basic_string_view<i8, CharTraitsI8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<basic_string<i8>, MatcherBaseValuePolicyStringEqMatcherStringView>(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn describe_impl_string_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<basic_string<i8>>::describe_negation_to_string(
                MatcherBaseValuePolicyStringEqMatcherStringView::get::<basic_string_view<i8, CharTraitsI8>>(m)
                    as *const ComparisonBase<basic_string<i8>>,
                os,
            );
        } else {
            ComparisonBase::<basic_string<i8>>::describe_to_string(
                MatcherBaseValuePolicyStringEqMatcherStringView::get::<basic_string_view<i8, CharTraitsI8>>(m)
                    as *const ComparisonBase<basic_string<i8>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_string_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const EqMatcher<basic_string<i8>>>(&mut make_tuple::<
            *const Self,
            *const EqMatcher<basic_string<i8>>,
            TupleStringEqMatcherPtrStringView,
            *const Self,
            *const EqMatcher<basic_string<i8>>,
        >(
            m,
            MatcherBaseValuePolicyStringEqMatcherStringView::get::<basic_string_view<i8, CharTraitsI8>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableStringView { V_TABLE_STRING_VIEW.p() }
}

impl MatcherBase<basic_string<i8>> {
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
            vtable: std::ptr::null::<MatcherBaseVTable<basic_string<i8>>>(),
            buffer: rt::zeroed!(MatcherBaseBuffer<basic_string<i8>>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_string_basic_string(this: *mut Self, m: *mut EqMatcher<basic_string<i8>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<basic_string<i8>>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<basic_string<i8>>);
        // NOLINT
        Self::init_eq_matcher::<*mut EqMatcher<basic_string<i8>>, basic_string<i8>, EqMatcher<basic_string<i8>>>(
            this, m,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn match_and_explain_impl_string_basic_string(
        m: *const Self,
        value: *const basic_string<i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<basic_string<i8>>::match_and_explain_string_string(
            MatcherBaseValuePolicyStringEqMatcherStringBasicString::get::<basic_string<i8>>(m)
                as *const ComparisonBase<basic_string<i8>>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn describe_impl_string_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<basic_string<i8>>::describe_negation_to_string(
                MatcherBaseValuePolicyStringEqMatcherStringBasicString::get::<basic_string<i8>>(m)
                    as *const ComparisonBase<basic_string<i8>>,
                os,
            );
        } else {
            ComparisonBase::<basic_string<i8>>::describe_to_string(
                MatcherBaseValuePolicyStringEqMatcherStringBasicString::get::<basic_string<i8>>(m)
                    as *const ComparisonBase<basic_string<i8>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_string_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const MatcherBase<basic_string<i8>>, *const EqMatcher<basic_string<i8>>>(&mut make_tuple::<
            *const MatcherBase<basic_string<i8>>,
            *const EqMatcher<basic_string<i8>>,
            TupleStringEqMatcherPtrString_2,
            *const MatcherBase<basic_string<i8>>,
            *const EqMatcher<basic_string<i8>>,
        >(
            m,
            MatcherBaseValuePolicyStringEqMatcherStringBasicString::get::<basic_string<i8>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<basic_string<i8>> {
        V_TABLE_STRING_BASIC_STRING.p()
    }
}

impl MatcherBaseStringViewBasicStringView {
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
            vtable: std::ptr::null::<MatcherBaseVTableStringViewBasicStringView>(),
            buffer: rt::zeroed!(MatcherBaseBufferStringViewBasicStringView),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn construct_from_m_string_view_basic_string_view(this: *mut Self, m: *mut EqMatcher<basic_string<i8>>) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableStringViewBasicStringView>();
        (*this).buffer = rt::zeroed!(MatcherBaseBufferStringViewBasicStringView);
        // NOLINT
        Self::init_eq_matcher::<*mut EqMatcher<basic_string<i8>>, basic_string<i8>, EqMatcher<basic_string<i8>>>(
            this, m,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE.0.0.slots as *const rt::Table;
        Self::destroy_2(this);
        MatcherDescriberInterface::destroy(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn match_and_explain_impl_plain_string(
        p0: *const Self,
        p1: *const basic_string_view<i8, CharTraitsI8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_impl::<basic_string<i8>, MatcherBaseValuePolicyStringEqMatcherStringViewBasicStringView>(
            p0, *p1, p2,
        )
    }

    #[inline]
    pub unsafe fn describe_impl_string_eq_matcher_value_policy(m: *const Self, os: *mut basic_ostream, negation: bool) {
        if negation {
            ComparisonBase::<basic_string<i8>>::describe_negation_to_string(
                MatcherBaseValuePolicyStringEqMatcherStringViewBasicStringView::get::<basic_string_view<i8, CharTraitsI8>>(
                    m,
                ) as *const ComparisonBase<basic_string<i8>>,
                os,
            );
        } else {
            ComparisonBase::<basic_string<i8>>::describe_to_string(
                MatcherBaseValuePolicyStringEqMatcherStringViewBasicStringView::get::<basic_string_view<i8, CharTraitsI8>>(
                    m,
                ) as *const ComparisonBase<basic_string<i8>>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn get_describer_impl_string_eq_matcher_value_policy(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the get_describer() function without support
        // from the impl, but some users really want to get their impl back when
        // they call get_describer().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_move::<*const Self, *const EqMatcher<basic_string<i8>>>(&mut make_tuple::<
            *const Self,
            *const EqMatcher<basic_string<i8>>,
            TupleStringEqMatcherPtrStringView_2,
            *const Self,
            *const EqMatcher<basic_string<i8>>,
        >(
            m,
            MatcherBaseValuePolicyStringEqMatcherStringViewBasicStringView::get::<basic_string_view<i8, CharTraitsI8>>(
                m,
            ),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableStringViewBasicStringView {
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
    pub unsafe fn construct<U: Copy>(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<U>)
    where
        ConstUniquePtr<MatcherInterfaceVtable<U>>: rt::Destroy,
        f64: KVTable_3<MatcherBaseValuePolicyMatcherInterfacePtr<f64, *const MatcherInterfaceVtable<U>>>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_F64_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<f64>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<f64>);
        Self::init::<
            *const MatcherInterfaceVtable<U>,
            MatcherBaseValuePolicyMatcherInterfacePtr<f64, *const MatcherInterfaceVtable<U>>,
        >(this, &raw mut impl_);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<f64>
    where
        f64: KVTable_3<P>,
    {
        <f64 as KVTable_3<P>>::value().p()
    }
}

impl MatcherBase<*mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self, mut impl_: *const MatcherInterfaceVtable<U>)
    where
        ConstUniquePtr<MatcherInterfaceVtable<U>>: rt::Destroy,
        *mut Node: KVTable<MatcherBaseValuePolicyMatcherInterfacePtr<*mut Node, *const MatcherInterfaceVtable<U>>>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*mut Node>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*mut Node>);
        Self::init::<
            *const MatcherInterfaceVtable<U>,
            MatcherBaseValuePolicyMatcherInterfacePtr<*mut Node, *const MatcherInterfaceVtable<U>>,
        >(this, &raw mut impl_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy, U: Copy>(this: *mut Self, m: T)
    where
        Self: Init_2<T, M, U>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*mut Node>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*mut Node>);
        // NOLINT
        <Self as Init_2<T, M, U>>::init(this, m);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*mut Node>
    where
        *mut Node: KVTable<P>,
    {
        <*mut Node as KVTable<P>>::value().p()
    }
}

impl MatcherBaseString {
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy>(this: *mut Self, m: T)
    where
        SharedPayloadStringEqMatcher: Construct_6<T>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_STRING_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTableString>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const basic_string<i8>>);
        // NOLINT
        Self::init_eq_matcher::<T, basic_string<i8>, M>(this, m);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTableString
    where
        *const basic_string<i8>: KVTable_4<P>,
    {
        <*const basic_string<i8> as KVTable_4<P>>::value().p()
    }
}

impl MatcherBase<*mut Isolate> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy, U: Copy>(this: *mut Self, m: T)
    where
        Self: Init_2<T, M, U>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_ISOLATE_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*mut Isolate>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*mut Isolate>);
        // NOLINT
        <Self as Init_2<T, M, U>>::init(this, m);
    }

    #[inline]
    pub unsafe fn get_v_table<T: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*mut Isolate>
    where
        *mut Isolate: KVTable_5<MatcherBaseValuePolicy<*mut Isolate, T>>,
    {
        <*mut Isolate as KVTable_5<MatcherBaseValuePolicy<*mut Isolate, T>>>::value().p()
    }
}

impl MatcherBase<*const *mut Node, *mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m_eq_matcher_move<T: Copy>(this: *mut Self, m: *mut EqMatcher<*mut T>)
    where
        *const *mut Node: KVTable_2<MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut T>>>,
    {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MATCHER_BASE_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable = std::ptr::null::<MatcherBaseVTable<*const *mut Node, *mut Node>>();
        (*this).buffer = rt::zeroed!(MatcherBaseBuffer<*const *mut Node>);
        // NOLINT
        Self::init::<EqMatcher<*mut T>, MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut T>>>(this, m);
    }

    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*const *mut Node, *mut Node>
    where
        *const *mut Node: KVTable_2<P>,
    {
        <*const *mut Node as KVTable_2<P>>::value().p()
    }
}

impl<T: Copy> MatcherBase<T> {
    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_base(
        m: *const Self,
        value: T,
        listener: *mut MatchResultListener,
    ) -> bool
    where
        T: Eq,
    {
        ComparisonBase::<T>::match_and_explain(
            MatcherBaseValuePolicy::<T, EqMatcher<T>>::get::<T>(m) as *const ComparisonBase<T>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn match_and_explain_impl_matcher_interface(
        m: *const Self,
        value: T,
        listener: *mut MatchResultListener,
    ) -> bool {
        let object = MatcherBaseValuePolicyMatcherInterfacePtr::<T, *const MatcherInterfaceVtable<T>>::get::<T>(m);
        ((**(object as *const *const MatcherInterfaceVtable_2<T>)).match_and_explain)(object, value, listener)
    }
}

impl MatcherBase<*const f64, f64> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*const f64, f64>
    where
        *const f64: KVTable_6<P>,
    {
        <*const f64 as KVTable_6<P>>::value().p()
    }
}

impl MatcherBase<*const i32, i32> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<*const i32, i32>
    where
        *const i32: KVTable_10<P>,
    {
        <*const i32 as KVTable_10<P>>::value().p()
    }
}

impl MatcherBase<*const TryAbortResult, TryAbortResult> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const TryAbortResult, TryAbortResult>
    where
        *const TryAbortResult: KVTable_7<P>,
    {
        <*const TryAbortResult as KVTable_7<P>>::value().p()
    }
}

impl MatcherBase<GCConfig> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<GCConfig>
    where
        GCConfig: KVTable_9<P>,
    {
        <GCConfig as KVTable_9<P>>::value().p()
    }
}

impl MatcherBase<f32> {
    #[inline]
    pub unsafe fn get_v_table<P: Copy>(this: *mut Self) -> *const MatcherBaseVTable<f32>
    where
        f32: KVTable_8<P>,
    {
        <f32 as KVTable_8<P>>::value().p()
    }
}

pub static V_TABLE_STRING_VIEW: rt::Const<MatcherBaseVTableStringView> = rt::Const::new(MatcherBaseVTableStringView {
    match_and_explain: Some(MatcherBaseStringView::match_and_explain_impl_plain_string),
    describe: Some(MatcherBaseStringView::describe_impl_string_eq_matcher_value_policy),
    get_describer: Some(MatcherBaseStringView::get_describer_impl_string_eq_matcher_value_policy),
    shared_destroy: Some(SharedPayloadStringEqMatcher::destroy_with_shared),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_STRING_VIEW_BASIC_STRING_VIEW: rt::Const<MatcherBaseVTableStringViewBasicStringView> =
    rt::Const::new(MatcherBaseVTableStringViewBasicStringView {
        match_and_explain: Some(MatcherBaseStringViewBasicStringView::match_and_explain_impl_plain_string),
        describe: Some(MatcherBaseStringViewBasicStringView::describe_impl_string_eq_matcher_value_policy),
        get_describer: Some(MatcherBaseStringViewBasicStringView::get_describer_impl_string_eq_matcher_value_policy),
        shared_destroy: Some(SharedPayloadStringEqMatcher::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

pub static V_TABLE_STRING: rt::Const<MatcherBaseVTableString> = rt::Const::new(MatcherBaseVTableString {
    match_and_explain: Some(MatcherBaseString::match_and_explain_impl_string_string),
    describe: Some(MatcherBaseString::describe_impl_string_eq_matcher_value_policy),
    get_describer: Some(MatcherBaseString::get_describer_impl_string_eq_matcher_value_policy),
    shared_destroy: Some(SharedPayloadStringEqMatcher::destroy_with_shared),
    _of: std::marker::PhantomData,
});

pub static V_TABLE_STRING_BASIC_STRING: rt::Const<MatcherBaseVTable<basic_string<i8>>> =
    rt::Const::new(MatcherBaseVTable::<basic_string<i8>, basic_string<i8>> {
        match_and_explain: Some(<MatcherBase<basic_string<i8>>>::match_and_explain_impl_string_basic_string),
        describe: Some(<MatcherBase<basic_string<i8>>>::describe_impl_string_eq_matcher_value_policy),
        get_describer: Some(<MatcherBase<basic_string<i8>>>::get_describer_impl_string_eq_matcher_value_policy),
        shared_destroy: Some(SharedPayloadStringEqMatcher::destroy_with_shared),
        _of: std::marker::PhantomData,
    });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_2<T, U = T> {
    pub destroy: unsafe fn(*mut MatcherBase<T, U>),
    pub delete: unsafe fn(*mut MatcherBase<T, U>),
    pub describe_to: unsafe fn(*const MatcherBase<T, U>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const MatcherBase<T, U>, *mut basic_ostream),
    pub _of: std::marker::PhantomData<T>,
}

pub type MatcherBaseVtableUseCounterFeature =
    MatcherBase_2<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherBaseVtableI32Span = MatcherBase_2<*const span<i32, *const i32>, span<i32, *const i32>>;

pub type MatcherBaseVtableI32Span_2 = MatcherBase_2<*const span<i32>, span<i32>>;

pub type MatcherBaseVtableString = MatcherBase_2<*const basic_string<i8>, basic_string<i8>>;

pub static MATCHER_BASE_STRING_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableString>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableString {
            destroy: MatcherBaseString::destroy,
            delete: |p0| unsafe {
                MatcherBaseString::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseString::describe_to,
            describe_negation_to: MatcherBaseString::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub type MatcherBaseVtableStringView =
    MatcherBase_2<*const basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>;

pub static MATCHER_BASE_STRING_VIEW_VTABLE: rt::Const<(rt::VTable<MatcherBaseVtableStringView>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBaseVtableStringView {
            destroy: MatcherBaseStringView::destroy,
            delete: |p0| unsafe {
                MatcherBaseStringView::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherBaseStringView::describe_to,
            describe_negation_to: MatcherBaseStringView::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub type MatcherBaseVtableEmbedderStackState =
    MatcherBase_2<*const tuple<EmbedderStackState>, tuple<EmbedderStackState>>;

pub type MatcherBaseVtableGCConfig = MatcherBase_2<*const tuple<GCConfig>, tuple<GCConfig>>;

pub type MatcherBaseVtableF64 = MatcherBase_2<*const tuple<f64>, tuple<f64>>;

pub type MatcherBaseVtableIdleTask = MatcherBase_2<
    *const tuple_2<UniquePtrIdleTask, *const SourceLocation>,
    tuple_2<UniquePtrIdleTask, *const SourceLocation>,
>;

pub type MatcherBaseVtableTask =
    MatcherBase_2<*const tuple_2<UniquePtrTask, *const SourceLocation>, tuple_2<UniquePtrTask, *const SourceLocation>>;

pub type MatcherBaseVtableUsize = MatcherBase_2<*const tuple<usize>, tuple<usize>>;

pub type MatcherBaseVtableIsolate = MatcherBase_2<*const tuple_2<*mut Isolate, u32>, tuple_2<*mut Isolate, u32>>;

pub type MatcherBaseVtableIsolate_2 = MatcherBase_2<*const tuple<*mut Isolate>, tuple<*mut Isolate>>;

pub type MatcherBaseVtableNodePtrTuple =
    MatcherBase_2<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherBaseVtableNodePtrTuple_2 = MatcherBase_2<*const tuple<*mut Node>, tuple<*mut Node>>;

pub type MatcherBaseVtableU32Array = MatcherBase_2<*const [u32; 4], [u32; 4]>;

pub type MatcherBaseVtableValue = MatcherBase_2<*const Local<Value>, Local<Value>>;

pub type MatcherBaseVtableI32Vector = MatcherBase_2<*const ConstVector<i32>, ConstVector<i32>>;

pub type MatcherBaseVtableI32Vector_2 = MatcherBase_2<*const Vector<i32>, Vector<i32>>;

pub type MatcherBaseVtableContext = MatcherBase_2<*const TNode<Context>, TNode<Context>>;

pub type MatcherBaseVtableInt32T = MatcherBase_2<*const TNode<Int32T>, TNode<Int32T>>;

pub type MatcherBaseVtableIntPtrT = MatcherBase_2<*const TNode<IntPtrT>, TNode<IntPtrT>>;

pub type MatcherBaseVtableObject = MatcherBase_2<*const TNode<Object>, TNode<Object>>;

pub type MatcherBaseVtableSmi = MatcherBase_2<*const TNode<Smi>, TNode<Smi>>;

pub type MatcherBaseVtableUint32T = MatcherBase_2<*const TNode<Uint32T>, TNode<Uint32T>>;

pub type MatcherBaseVtableUintPtrT = MatcherBase_2<*const TNode<UintPtrT>, TNode<UintPtrT>>;

pub type MatcherBaseVtableBasicBlock = MatcherBase_2<*const ZoneVector<*mut BasicBlock>, ZoneVector<*mut BasicBlock>>;

pub type MatcherBaseVtableNodePtrZoneVector = MatcherBase_2<*const ZoneVector<*mut Node>, ZoneVector<*mut Node>>;

pub type MatcherBaseVtableU32BitMask = MatcherBase_2<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub static MATCHER_BASE_VTABLE: rt::Const<(rt::VTable<MatcherBase_2<basic_string<i8>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_2::<basic_string<i8>, basic_string<i8>> {
            destroy: <MatcherBase<basic_string<i8>>>::destroy,
            delete: |p0| unsafe {
                <MatcherBase<basic_string<i8>>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <MatcherBase<basic_string<i8>>>::describe_to,
            describe_negation_to: <MatcherBase<basic_string<i8>>>::describe_negation_to,
            _of: std::marker::PhantomData,
        },
    },));

pub type MatcherBaseVtableStringViewBasicStringView = MatcherBase_2<basic_string_view<i8, CharTraitsI8>>;

pub static MATCHER_BASE_STRING_VIEW_BASIC_STRING_VIEW_VTABLE: rt::Const<(
    rt::VTable<MatcherBaseVtableStringViewBasicStringView>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherBaseVtableStringViewBasicStringView {
        destroy: MatcherBaseStringViewBasicStringView::destroy,
        delete: |p0| unsafe {
            MatcherBaseStringViewBasicStringView::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherBaseStringViewBasicStringView::describe_to,
        describe_negation_to: MatcherBaseStringViewBasicStringView::describe_negation_to,
        _of: std::marker::PhantomData,
    },
},));

pub type MatcherBaseVtableFn = MatcherBase_2<FunctionRef<unsafe fn(usize) -> bool>>;

pub trait DescribeTo: Sized {
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream);
}

pub trait DescribeTo_2: Sized {
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream);
}

pub trait DescribeTo_5: Sized {
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream);
}

pub trait DescribeTo_4: Sized {
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream);
}

pub trait DescribeTo_3: Sized {
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream);
}

pub trait DescribeTo_6: Sized {
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream);
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const *mut i8, *mut i8> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const *mut i8, *mut i8>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const f64, f64> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const f64, f64>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const i32, i32> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const i32, i32>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseI32Span {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseI32Span::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseI32Span_2 {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseI32Span_2::describe_to(this, os) }
}

impl DescribeTo for MatcherBaseString {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseString::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseEmbedderStackState {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBaseEmbedderStackState::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseGCConfig {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseGCConfig::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseF64 {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseF64::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseIdleTask {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseIdleTask::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseTask {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseTask::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBase<*const TupleF64Task, TupleF64Task> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const TupleF64Task, TupleF64Task>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseUsize {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseUsize::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseIsolate {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseIsolate::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBase<*const TupleObjectLocal, TupleObjectLocal> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseIsolate_2 {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseIsolate_2::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBase<*const TupleFn, TupleFn> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const TupleFn, TupleFn>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBase<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseNodePtrTuple {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseNodePtrTuple::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_2 for MatcherBaseNodePtrTuple_2 {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBaseNodePtrTuple_2::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const UniquePtrTask, UniquePtrTask> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const UniquePtrTask, UniquePtrTask>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const UnorderedSetString, UnorderedSetString> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const UnorderedSetString, UnorderedSetString>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const VectorI32Allocator, VectorI32Allocator> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const VectorStringAllocator, VectorStringAllocator> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const VectorWasmType, VectorWasmType> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const VectorWasmType, VectorWasmType>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const VectorU16Allocator, VectorU16Allocator> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseU32Array {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseU32Array::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const usize, usize> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const usize, usize>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseValue {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseValue::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseI32Vector {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseI32Vector::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseI32Vector_2 {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseI32Vector_2::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseContext {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseContext::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseInt32T {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseInt32T::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseIntPtrT {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseIntPtrT::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseObject {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseObject::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseSmi {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseSmi::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseUint32T {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseUint32T::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseUintPtrT {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseUintPtrT::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const TryAbortResult, TryAbortResult> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseBasicBlock {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseBasicBlock::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseNodePtrZoneVector {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBaseNodePtrZoneVector::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const BasicBlock, BasicBlock> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const BasicBlock, BasicBlock>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const NodeInputs, NodeInputs> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const NodeInputs, NodeInputs>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const NodeUses, NodeUses> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const NodeUses, NodeUses>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBaseU32BitMask {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseU32BitMask::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const BitMaskUsize, BitMaskUsize> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const BitMaskUsize, BitMaskUsize>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const Status, Status> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const Status, Status>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_5 for MatcherBase<EmbedderStackState> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<EmbedderStackState>>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_5 for MatcherBase<GCConfig> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { <MatcherBase<GCConfig>>::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_4 for MatcherBase<UniquePtrIdleTask> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<UniquePtrIdleTask>>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_4 for MatcherBase<UniquePtrTask> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<UniquePtrTask>>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_3 for MatcherBase<*mut Isolate> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Isolate>>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_6 for MatcherBase<Local<v8_object::Object>> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<Local<v8_object::Object>>>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_6 for MatcherBase<Local<SharedArrayBuffer>> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<Local<SharedArrayBuffer>>>::describe_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeTo_5 for MatcherBaseFn {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { MatcherBaseFn::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo_3 for MatcherBase<*mut Node> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) { <MatcherBase<*mut Node>>::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
impl DescribeTo for MatcherBase<*const *mut Node, *mut Node> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const *mut Node, *mut Node>::describe_to(this, os)
    }
}

pub trait DescribeNegationTo: Sized {
    unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream);
}

#[cfg(feature = "unittests")]
impl DescribeNegationTo for MatcherBase<*const i32, i32> {
    #[inline(always)]
    unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const i32, i32>::describe_negation_to(this, os)
    }
}

impl DescribeNegationTo for MatcherBaseString {
    #[inline(always)]
    unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBaseString::describe_negation_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeNegationTo for MatcherBase<*const TryAbortResult, TryAbortResult> {
    #[inline(always)]
    unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_negation_to(this, os)
    }
}

#[cfg(feature = "unittests")]
impl DescribeNegationTo for MatcherBase<*const *mut Node, *mut Node> {
    #[inline(always)]
    unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to(this, os)
    }
}

pub trait Construct_5<T, M>: Sized {
    unsafe fn construct(this: *mut MatcherBaseString, m: T);
}

#[cfg(feature = "unittests")]
impl Construct_5<*const EqMatcher<*const i8>, *const EqMatcher<*const i8>> for MatcherBaseString {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const EqMatcher<*const i8>) {
        MatcherBaseString::construct_from_m_string(this, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct_5<*const EqMatcher<basic_string<i8>>, *const EqMatcher<basic_string<i8>>> for MatcherBaseString {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const EqMatcher<basic_string<i8>>) {
        MatcherBaseString::construct_from_m::<*const EqMatcher<basic_string<i8>>, *const EqMatcher<basic_string<i8>>>(
            this, m,
        )
    }
}

impl Construct_5<*mut EqMatcher<basic_string<i8>>, EqMatcher<basic_string<i8>>> for MatcherBaseString {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *mut EqMatcher<basic_string<i8>>) {
        MatcherBaseString::construct_from_m::<*mut EqMatcher<basic_string<i8>>, EqMatcher<basic_string<i8>>>(this, m)
    }
}

pub trait Destroy_2: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl Destroy_2 for MatcherBaseEmbedderStackState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherBaseEmbedderStackState::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Destroy_2 for MatcherBaseIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherBaseIdleTask::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Destroy_2 for MatcherBase<*const TupleF64Task, TupleF64Task> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherBase::<*const TupleF64Task, TupleF64Task>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Destroy_2 for MatcherBase<*const TupleFn, TupleFn> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherBase::<*const TupleFn, TupleFn>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Destroy_2 for MatcherBase<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherBase::<*const TupleNodePtrNodeU32, TupleNodePtrNodeU32>::destroy(this) }
}

pub type MatcherBaseVTableUseCounterFeature =
    MatcherBaseVTable<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherBaseVTableI32Span = MatcherBaseVTable<*const span<i32, *const i32>, span<i32, *const i32>>;

pub type MatcherBaseVTableI32Span_2 = MatcherBaseVTable<*const span<i32>, span<i32>>;

pub type MatcherBaseVTableString = MatcherBaseVTable<*const basic_string<i8>, basic_string<i8>>;

pub type MatcherBaseVTableStringView =
    MatcherBaseVTable<*const basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>;

pub type MatcherBaseVTableEmbedderStackState =
    MatcherBaseVTable<*const tuple<EmbedderStackState>, tuple<EmbedderStackState>>;

pub type MatcherBaseVTableGCConfig = MatcherBaseVTable<*const tuple<GCConfig>, tuple<GCConfig>>;

pub type MatcherBaseVTableF64 = MatcherBaseVTable<*const tuple<f64>, tuple<f64>>;

pub type MatcherBaseVTableIdleTask = MatcherBaseVTable<
    *const tuple_2<UniquePtrIdleTask, *const SourceLocation>,
    tuple_2<UniquePtrIdleTask, *const SourceLocation>,
>;

pub type MatcherBaseVTableTask = MatcherBaseVTable<
    *const tuple_2<UniquePtrTask, *const SourceLocation>,
    tuple_2<UniquePtrTask, *const SourceLocation>,
>;

pub type MatcherBaseVTableUsize = MatcherBaseVTable<*const tuple<usize>, tuple<usize>>;

pub type MatcherBaseVTableIsolate = MatcherBaseVTable<*const tuple_2<*mut Isolate, u32>, tuple_2<*mut Isolate, u32>>;

pub type MatcherBaseVTableIsolate_2 = MatcherBaseVTable<*const tuple<*mut Isolate>, tuple<*mut Isolate>>;

pub type MatcherBaseVTableNodePtrTuple =
    MatcherBaseVTable<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherBaseVTableNodePtrTuple_2 = MatcherBaseVTable<*const tuple<*mut Node>, tuple<*mut Node>>;

pub type MatcherBaseVTableU32Array = MatcherBaseVTable<*const [u32; 4], [u32; 4]>;

pub type MatcherBaseVTableValue = MatcherBaseVTable<*const Local<Value>, Local<Value>>;

pub type MatcherBaseVTableI32Vector = MatcherBaseVTable<*const ConstVector<i32>, ConstVector<i32>>;

pub type MatcherBaseVTableI32Vector_2 = MatcherBaseVTable<*const Vector<i32>, Vector<i32>>;

pub type MatcherBaseVTableContext = MatcherBaseVTable<*const TNode<Context>, TNode<Context>>;

pub type MatcherBaseVTableInt32T = MatcherBaseVTable<*const TNode<Int32T>, TNode<Int32T>>;

pub type MatcherBaseVTableIntPtrT = MatcherBaseVTable<*const TNode<IntPtrT>, TNode<IntPtrT>>;

pub type MatcherBaseVTableObject = MatcherBaseVTable<*const TNode<Object>, TNode<Object>>;

pub type MatcherBaseVTableSmi = MatcherBaseVTable<*const TNode<Smi>, TNode<Smi>>;

pub type MatcherBaseVTableUint32T = MatcherBaseVTable<*const TNode<Uint32T>, TNode<Uint32T>>;

pub type MatcherBaseVTableUintPtrT = MatcherBaseVTable<*const TNode<UintPtrT>, TNode<UintPtrT>>;

pub type MatcherBaseVTableBasicBlock =
    MatcherBaseVTable<*const ZoneVector<*mut BasicBlock>, ZoneVector<*mut BasicBlock>>;

pub type MatcherBaseVTableNodePtrZoneVector = MatcherBaseVTable<*const ZoneVector<*mut Node>, ZoneVector<*mut Node>>;

pub type MatcherBaseVTableU32BitMask = MatcherBaseVTable<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub type MatcherBaseVTableStringViewBasicStringView = MatcherBaseVTable<basic_string_view<i8, CharTraitsI8>>;

pub type MatcherBaseVTableFn = MatcherBaseVTable<FunctionRef<unsafe fn(usize) -> bool>>;

pub trait GetVTable<T, U, P>: Sized {
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<T, U>;
}

#[cfg(feature = "unittests")]
impl GetVTable<*const *mut i8, *mut i8, MatcherBaseValuePolicyI8> for MatcherBase<*const *mut i8, *mut i8> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut i8, *mut i8> {
        MatcherBase::<*const *mut i8, *mut i8>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const EmbedderStackState, EmbedderStackState, MatcherBaseValuePolicyEmbedderStackState>
    for MatcherBase<*const EmbedderStackState, EmbedderStackState>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const EmbedderStackState, EmbedderStackState> {
        MatcherBase::<*const EmbedderStackState, EmbedderStackState>::get_v_table(this)
    }
}

impl<P: Copy> GetVTable<*const f64, f64, P> for MatcherBase<*const f64, f64>
where
    *const f64: KVTable_6<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const f64, f64> {
        MatcherBase::<*const f64, f64>::get_v_table::<P>(this)
    }
}

impl<P: Copy> GetVTable<*const i32, i32, P> for MatcherBase<*const i32, i32>
where
    *const i32: KVTable_10<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const i32, i32> {
        MatcherBase::<*const i32, i32>::get_v_table::<P>(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const MapI32UseCounterFeature,
        MapI32UseCounterFeature,
        MatcherBaseValuePolicyUseCounterFeatureMapMatcherInterfacePtr,
    > for MatcherBase<*const MapI32UseCounterFeature, MapI32UseCounterFeature>
{
    #[inline(always)]
    unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const MapI32UseCounterFeature, MapI32UseCounterFeature> {
        MatcherBase::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const pair<UseCounterFeature, i32>,
        pair<UseCounterFeature, i32>,
        MatcherBaseValuePolicyUseCounterFeaturePairEqMatcher,
    > for MatcherBaseUseCounterFeature
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUseCounterFeature {
        MatcherBaseUseCounterFeature::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const span<i32, *const i32>, span<i32, *const i32>, MatcherBaseValuePolicyI32SpanMatcherInterfacePtr>
    for MatcherBaseI32Span
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Span { MatcherBaseI32Span::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const span<i32>, span<i32>, MatcherBaseValuePolicyI32SpanMatcherInterfacePtr_2>
    for MatcherBaseI32Span_2
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Span_2 {
        MatcherBaseI32Span_2::get_v_table(this)
    }
}

impl<P: Copy> GetVTable<*const basic_string<i8>, basic_string<i8>, P> for MatcherBaseString
where
    *const basic_string<i8>: KVTable_4<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableString {
        MatcherBaseString::get_v_table::<P>(this)
    }
}

impl
    GetVTable<
        *const basic_string_view<i8, CharTraitsI8>,
        basic_string_view<i8, CharTraitsI8>,
        MatcherBaseValuePolicyStringEqMatcherStringView,
    > for MatcherBaseStringView
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableStringView {
        MatcherBaseStringView::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const tuple_5, tuple_5, MatcherBaseValuePolicy<*const tuple_5, AnythingMatcher>>
    for MatcherBase<*const tuple_5, tuple_5>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const tuple_5, tuple_5> {
        MatcherBase::<*const tuple_5, tuple_5>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const tuple<GCConfig>, tuple<GCConfig>, MatcherBaseValuePolicyAnythingMatcherGCConfig>
    for MatcherBaseGCConfig
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableGCConfig {
        MatcherBaseGCConfig::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const tuple<f64>, tuple<f64>, MatcherBaseValuePolicyAnythingMatcherF64> for MatcherBaseF64 {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableF64 { MatcherBaseF64::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const tuple_2<UniquePtrTask, *const SourceLocation>,
        tuple_2<UniquePtrTask, *const SourceLocation>,
        MatcherBaseValuePolicyAnythingMatcherTask,
    > for MatcherBaseTask
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableTask { MatcherBaseTask::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const tuple<usize>, tuple<usize>, MatcherBaseValuePolicyAnythingMatcherUsize> for MatcherBaseUsize {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUsize { MatcherBaseUsize::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const tuple_2<*mut Isolate, u32>,
        tuple_2<*mut Isolate, u32>,
        MatcherBaseValuePolicyAnythingMatcherIsolate,
    > for MatcherBaseIsolate
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableIsolate { MatcherBaseIsolate::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const TupleObjectLocal,
        TupleObjectLocal,
        MatcherBaseValuePolicy<*const TupleObjectLocal, AnythingMatcher>,
    > for MatcherBase<*const TupleObjectLocal, TupleObjectLocal>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TupleObjectLocal, TupleObjectLocal> {
        MatcherBase::<*const TupleObjectLocal, TupleObjectLocal>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const TupleSharedArrayBufferLocal,
        TupleSharedArrayBufferLocal,
        MatcherBaseValuePolicy<*const TupleSharedArrayBufferLocal, AnythingMatcher>,
    > for MatcherBase<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>
{
    #[inline(always)]
    unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal> {
        MatcherBase::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const tuple<*mut Isolate>, tuple<*mut Isolate>, MatcherBaseValuePolicyAnythingMatcherIsolate_2>
    for MatcherBaseIsolate_2
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableIsolate_2 {
        MatcherBaseIsolate_2::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const TupleNodePtrNodeNode_3,
        TupleNodePtrNodeNode_3,
        MatcherBaseValuePolicy<*const TupleNodePtrNodeNode_3, AnythingMatcher>,
    > for MatcherBase<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>
{
    #[inline(always)]
    unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3> {
        MatcherBase::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const tuple_2<*mut Node, *mut Node>,
        tuple_2<*mut Node, *mut Node>,
        MatcherBaseValuePolicyAnythingMatcherNode,
    > for MatcherBaseNodePtrTuple
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableNodePtrTuple {
        MatcherBaseNodePtrTuple::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const tuple<*mut Node>, tuple<*mut Node>, MatcherBaseValuePolicyAnythingMatcherNode_2>
    for MatcherBaseNodePtrTuple_2
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableNodePtrTuple_2 {
        MatcherBaseNodePtrTuple_2::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const UniquePtrTask, UniquePtrTask, MatcherBaseValuePolicyTask>
    for MatcherBase<*const UniquePtrTask, UniquePtrTask>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const UniquePtrTask, UniquePtrTask> {
        MatcherBase::<*const UniquePtrTask, UniquePtrTask>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const UnorderedSetString,
        UnorderedSetString,
        MatcherBaseValuePolicyStringUnorderedSetMatcherInterfacePtr,
    > for MatcherBase<*const UnorderedSetString, UnorderedSetString>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const UnorderedSetString, UnorderedSetString> {
        MatcherBase::<*const UnorderedSetString, UnorderedSetString>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const VectorI32Allocator, VectorI32Allocator, MatcherBaseValuePolicyI32VectorMatcherInterfacePtr>
    for MatcherBase<*const VectorI32Allocator, VectorI32Allocator>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const VectorI32Allocator, VectorI32Allocator> {
        MatcherBase::<*const VectorI32Allocator, VectorI32Allocator>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const VectorStringAllocator,
        VectorStringAllocator,
        MatcherBaseValuePolicyStringVectorMatcherInterfacePtr,
    > for MatcherBase<*const VectorStringAllocator, VectorStringAllocator>
{
    #[inline(always)]
    unsafe fn get_v_table(
        this: *mut Self,
    ) -> *const MatcherBaseVTable<*const VectorStringAllocator, VectorStringAllocator> {
        MatcherBase::<*const VectorStringAllocator, VectorStringAllocator>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const VectorWasmType, VectorWasmType, MatcherBaseValuePolicyU8VectorMatcherInterfacePtr>
    for MatcherBase<*const VectorWasmType, VectorWasmType>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const VectorWasmType, VectorWasmType> {
        MatcherBase::<*const VectorWasmType, VectorWasmType>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const VectorU16Allocator, VectorU16Allocator, MatcherBaseValuePolicyU16VectorMatcherInterfacePtr>
    for MatcherBase<*const VectorU16Allocator, VectorU16Allocator>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const VectorU16Allocator, VectorU16Allocator> {
        MatcherBase::<*const VectorU16Allocator, VectorU16Allocator>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const u8, u8, MatcherBaseValuePolicyU8EqMatcher> for MatcherBase<*const u8, u8> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u8, u8> {
        MatcherBase::<*const u8, u8>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const u32, u32, MatcherBaseValuePolicyU32EqMatcherU32> for MatcherBase<*const u32, u32> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u32, u32> {
        MatcherBase::<*const u32, u32>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const [u32; 4], [u32; 4], MatcherBaseValuePolicyU32ArrayMatcherInterfacePtr> for MatcherBaseU32Array {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableU32Array {
        MatcherBaseU32Array::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const usize, usize, MatcherBaseValuePolicyU32EqMatcherUsize> for MatcherBase<*const usize, usize> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const usize, usize> {
        MatcherBase::<*const usize, usize>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const u16, u16, MatcherBaseValuePolicyU16EqMatcher> for MatcherBase<*const u16, u16> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const u16, u16> {
        MatcherBase::<*const u16, u16>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const Local<Value>, Local<Value>, MatcherBaseValuePolicyValue> for MatcherBaseValue {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableValue { MatcherBaseValue::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const SourceLocation, SourceLocation, MatcherBaseValuePolicy<*const SourceLocation, AnythingMatcher>>
    for MatcherBase<*const SourceLocation, SourceLocation>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const SourceLocation, SourceLocation> {
        MatcherBase::<*const SourceLocation, SourceLocation>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const ConstVector<i32>, ConstVector<i32>, MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_2>
    for MatcherBaseI32Vector
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Vector {
        MatcherBaseI32Vector::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const Vector<i32>, Vector<i32>, MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_3>
    for MatcherBaseI32Vector_2
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableI32Vector_2 {
        MatcherBaseI32Vector_2::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const TNode<Context>, TNode<Context>, MatcherBaseValuePolicyContextTNodeMatcherInterfacePtr>
    for MatcherBaseContext
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableContext { MatcherBaseContext::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const TNode<Int32T>, TNode<Int32T>, MatcherBaseValuePolicyInt32T> for MatcherBaseInt32T {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableInt32T { MatcherBaseInt32T::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const TNode<IntPtrT>, TNode<IntPtrT>, MatcherBaseValuePolicyIntPtrTTNodeMatcherInterfacePtr>
    for MatcherBaseIntPtrT
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableIntPtrT { MatcherBaseIntPtrT::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const TNode<Object>, TNode<Object>, MatcherBaseValuePolicyObjectTNodeMatcherInterfacePtr>
    for MatcherBaseObject
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableObject { MatcherBaseObject::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const TNode<Smi>, TNode<Smi>, MatcherBaseValuePolicySmi> for MatcherBaseSmi {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableSmi { MatcherBaseSmi::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const TNode<Uint32T>, TNode<Uint32T>, MatcherBaseValuePolicyUint32TTNodeMatcherInterfacePtr>
    for MatcherBaseUint32T
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUint32T { MatcherBaseUint32T::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const TNode<UintPtrT>, TNode<UintPtrT>, MatcherBaseValuePolicyUintPtrT> for MatcherBaseUintPtrT {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableUintPtrT {
        MatcherBaseUintPtrT::get_v_table(this)
    }
}

impl<P: Copy> GetVTable<*const TryAbortResult, TryAbortResult, P> for MatcherBase<*const TryAbortResult, TryAbortResult>
where
    *const TryAbortResult: KVTable_7<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const TryAbortResult, TryAbortResult> {
        MatcherBase::<*const TryAbortResult, TryAbortResult>::get_v_table::<P>(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const ZoneVector<*mut BasicBlock>,
        ZoneVector<*mut BasicBlock>,
        MatcherBaseValuePolicyBasicBlockPtrZoneVectorMatcherInterfacePtr,
    > for MatcherBaseBasicBlock
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableBasicBlock {
        MatcherBaseBasicBlock::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const ZoneVector<*mut Node>,
        ZoneVector<*mut Node>,
        MatcherBaseValuePolicyNodePtrZoneVectorMatcherInterfacePtr,
    > for MatcherBaseNodePtrZoneVector
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableNodePtrZoneVector {
        MatcherBaseNodePtrZoneVector::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const BasicBlock, BasicBlock, MatcherBaseValuePolicyBasicBlockMatcherInterfacePtr>
    for MatcherBase<*const BasicBlock, BasicBlock>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const BasicBlock, BasicBlock> {
        MatcherBase::<*const BasicBlock, BasicBlock>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl
    GetVTable<
        *const CallDescriptor,
        *const CallDescriptor,
        MatcherBaseValuePolicy<*const CallDescriptor, AnythingMatcher>,
    > for MatcherBase<*const CallDescriptor>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const CallDescriptor> {
        <MatcherBase<*const CallDescriptor>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const NodeInputs, NodeInputs, MatcherBaseValuePolicyNodeInputs>
    for MatcherBase<*const NodeInputs, NodeInputs>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeInputs, NodeInputs> {
        MatcherBase::<*const NodeInputs, NodeInputs>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const NodeUses, NodeUses, MatcherBaseValuePolicyNodeUses> for MatcherBase<*const NodeUses, NodeUses> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const NodeUses, NodeUses> {
        MatcherBase::<*const NodeUses, NodeUses>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const BitMask<u32, 16>, BitMask<u32, 16>, MatcherBaseValuePolicyU32BitMaskMatcherInterfacePtr>
    for MatcherBaseU32BitMask
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableU32BitMask {
        MatcherBaseU32BitMask::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const BitMaskUsize, BitMaskUsize, MatcherBaseValuePolicyUsizeBitMaskMatcherInterfacePtr>
    for MatcherBase<*const BitMaskUsize, BitMaskUsize>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const BitMaskUsize, BitMaskUsize> {
        MatcherBase::<*const BitMaskUsize, BitMaskUsize>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const Status, Status, MatcherBaseValuePolicyStatus> for MatcherBase<*const Status, Status> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const Status, Status> {
        MatcherBase::<*const Status, Status>::get_v_table(this)
    }
}

impl<P: Copy> GetVTable<GCConfig, GCConfig, P> for MatcherBase<GCConfig>
where
    GCConfig: KVTable_9<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<GCConfig> {
        <MatcherBase<GCConfig>>::get_v_table::<P>(this)
    }
}

impl<P: Copy> GetVTable<f64, f64, P> for MatcherBase<f64>
where
    f64: KVTable_3<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<f64> {
        <MatcherBase<f64>>::get_v_table::<P>(this)
    }
}

impl<P: Copy> GetVTable<f32, f32, P> for MatcherBase<f32>
where
    f32: KVTable_8<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<f32> {
        <MatcherBase<f32>>::get_v_table::<P>(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<i32, i32, MatcherBaseValuePolicyI32EqMatcher_2> for MatcherBase<i32> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<i32> { <MatcherBase<i32>>::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<isize, isize, MatcherBaseValuePolicyIsize> for MatcherBase<isize> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<isize> {
        <MatcherBase<isize>>::get_v_table(this)
    }
}

impl GetVTable<basic_string<i8>, basic_string<i8>, MatcherBaseValuePolicyStringEqMatcherStringBasicString>
    for MatcherBase<basic_string<i8>>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<basic_string<i8>> {
        <MatcherBase<basic_string<i8>>>::get_v_table(this)
    }
}

impl
    GetVTable<
        basic_string_view<i8, CharTraitsI8>,
        basic_string_view<i8, CharTraitsI8>,
        MatcherBaseValuePolicyStringEqMatcherStringViewBasicStringView,
    > for MatcherBaseStringViewBasicStringView
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTableStringViewBasicStringView {
        MatcherBaseStringViewBasicStringView::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<UniquePtrTask, UniquePtrTask, MatcherBaseValuePolicy<UniquePtrTask, AnythingMatcher>>
    for MatcherBase<UniquePtrTask>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<UniquePtrTask> {
        <MatcherBase<UniquePtrTask>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<u32, u32, MatcherBaseValuePolicyU32EqMatcherU32_2> for MatcherBase<u32> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<u32> { <MatcherBase<u32>>::get_v_table(this) }
}

#[cfg(feature = "unittests")]
impl GetVTable<usize, usize, MatcherBaseValuePolicyUsizeEqMatcher> for MatcherBase<usize> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<usize> {
        <MatcherBase<usize>>::get_v_table(this)
    }
}

impl<T: Copy> GetVTable<*mut Isolate, *mut Isolate, MatcherBaseValuePolicy<*mut Isolate, T>>
    for MatcherBase<*mut Isolate>
where
    *mut Isolate: KVTable_5<MatcherBaseValuePolicy<*mut Isolate, T>>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*mut Isolate> {
        <MatcherBase<*mut Isolate>>::get_v_table::<T>(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<Local<v8_object::Object>, Local<v8_object::Object>, MatcherBaseValuePolicyAnythingMatcherObject>
    for MatcherBase<Local<v8_object::Object>>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Local<v8_object::Object>> {
        <MatcherBase<Local<v8_object::Object>>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>, MatcherBaseValuePolicySharedArrayBuffer>
    for MatcherBase<Local<SharedArrayBuffer>>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Local<SharedArrayBuffer>> {
        <MatcherBase<Local<SharedArrayBuffer>>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<ExternalReference, ExternalReference, MatcherBaseValuePolicyExternalReference>
    for MatcherBase<ExternalReference>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<ExternalReference> {
        <MatcherBase<ExternalReference>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<Handle<HeapObject>, Handle<HeapObject>, MatcherBaseValuePolicyHeapObjectHandleEqMatcher>
    for MatcherBase<Handle<HeapObject>>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Handle<HeapObject>> {
        <MatcherBase<Handle<HeapObject>>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<MachineRepresentation, MachineRepresentation, MatcherBaseValuePolicyMachineRepresentation>
    for MatcherBase<MachineRepresentation>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<MachineRepresentation> {
        <MatcherBase<MachineRepresentation>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<MachineType, MachineType, MatcherBaseValuePolicyMachineType> for MatcherBase<MachineType> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<MachineType> {
        <MatcherBase<MachineType>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<*const *mut BasicBlock, *mut BasicBlock, MatcherBaseValuePolicyBasicBlockPtrEqMatcher>
    for MatcherBase<*const *mut BasicBlock, *mut BasicBlock>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut BasicBlock, *mut BasicBlock> {
        MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<FieldAccess, FieldAccess, MatcherBaseValuePolicyFieldAccess> for MatcherBase<FieldAccess> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<FieldAccess> {
        <MatcherBase<FieldAccess>>::get_v_table(this)
    }
}

impl<P: Copy> GetVTable<*mut Node, *mut Node, P> for MatcherBase<*mut Node>
where
    *mut Node: KVTable<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*mut Node> {
        <MatcherBase<*mut Node>>::get_v_table::<P>(this)
    }
}

impl<P: Copy> GetVTable<*const *mut Node, *mut Node, P> for MatcherBase<*const *mut Node, *mut Node>
where
    *const *mut Node: KVTable_2<P>,
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<*const *mut Node, *mut Node> {
        MatcherBase::<*const *mut Node, *mut Node>::get_v_table::<P>(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<NumberOperationHint, NumberOperationHint, MatcherBaseValuePolicyNumberOperationHint>
    for MatcherBase<NumberOperationHint>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<NumberOperationHint> {
        <MatcherBase<NumberOperationHint>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<StoreRepresentation, StoreRepresentation, MatcherBaseValuePolicyStoreRepresentation>
    for MatcherBase<StoreRepresentation>
{
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<StoreRepresentation> {
        <MatcherBase<StoreRepresentation>>::get_v_table(this)
    }
}

#[cfg(feature = "unittests")]
impl GetVTable<Status, Status, MatcherBaseValuePolicyStatus_2> for MatcherBase<Status> {
    #[inline(always)]
    unsafe fn get_v_table(this: *mut Self) -> *const MatcherBaseVTable<Status> {
        <MatcherBase<Status>>::get_v_table(this)
    }
}

pub trait KVTable_9<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<GCConfig>>;
}

pub trait KVTable_3<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f64>>;
}

pub trait KVTable_7<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>>;
}

pub trait KVTable_5<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Isolate>>;
}

pub trait KVTable<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>>;
}

pub trait KVTable_10<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const i32, i32>>;
}

pub trait KVTable_4<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTableString>;
}

pub trait KVTable_2<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>>;
}

pub trait KVTable_8<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f32>>;
}

pub trait KVTable_6<P>: Sized {
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const f64, f64>>;
}

#[cfg(feature = "unittests")]
impl KVTable_9<MatcherBaseValuePolicy<GCConfig, AnythingMatcher>> for GCConfig {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<GCConfig>> { &V_TABLE_ANYTHING_MATCHER_GC_CONFIG }
}

#[cfg(feature = "unittests")]
impl KVTable_9<MatcherBaseValuePolicyGCConfig> for GCConfig {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<GCConfig>> { &V_TABLE_GC_CONFIG }
}

#[cfg(feature = "unittests")]
impl KVTable_3<MatcherBaseValuePolicyF64EqMatcher_2> for f64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f64>> { &V_TABLE_F64_EQ_MATCHER_VALUE_POLICY }
}

#[cfg(feature = "unittests")]
impl KVTable_3<MatcherBaseValuePolicyF64MatcherInterfacePtr_2> for f64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f64>> {
        &V_TABLE_F64_MATCHER_INTERFACE_PTR_VALUE_POLICY_2
    }
}

#[cfg(feature = "unittests")]
impl KVTable_3<MatcherBaseValuePolicyF64MatcherInterfacePtr_3> for f64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f64>> { &V_TABLE_F64_MATCHER_INTERFACE_PTR_VALUE_POLICY }
}

#[cfg(feature = "unittests")]
impl KVTable_7<MatcherBaseValuePolicyTryAbortResultEqMatcher> for *const TryAbortResult {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>> {
        &V_TABLE_TRY_ABORT_RESULT_EQ_MATCHER_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable_7<MatcherBaseValuePolicyTryAbortResultMatcherInterfacePtr> for *const TryAbortResult {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const TryAbortResult, TryAbortResult>> {
        &V_TABLE_TRY_ABORT_RESULT_MATCHER_INTERFACE_PTR_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable_5<MatcherBaseValuePolicy<*mut Isolate, AnythingMatcher>> for *mut Isolate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Isolate>> { &V_TABLE_ANYTHING_MATCHER_ISOLATE_PTR }
}

#[cfg(feature = "unittests")]
impl KVTable_5<MatcherBaseValuePolicyIsolate> for *mut Isolate {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Isolate>> { &V_TABLE_ISOLATE }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicyNodePtrMatcherInterfacePtr> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> {
        &V_TABLE_NODE_PTR_MATCHER_INTERFACE_PTR_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicyContextTNodeEqMatcher> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> {
        &V_TABLE_CONTEXT_T_NODE_EQ_MATCHER_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicyUint32TTNodeEqMatcher> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> {
        &V_TABLE_UINT32_T_T_NODE_EQ_MATCHER_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicy<*mut Node, AnythingMatcher>> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> { &V_TABLE_ANYTHING_MATCHER_NODE_PTR }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicyWord32T> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> { &V_TABLE_WORD32_T }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicyIntPtrTTNodeEqMatcher> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> {
        &V_TABLE_INT_PTR_T_T_NODE_EQ_MATCHER_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicyNodePtrEqMatcher> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> { &V_TABLE_NODE_PTR_EQ_MATCHER_VALUE_POLICY }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_2> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> {
        &V_TABLE_NODE_PTR_MATCHER_INTERFACE_PTR_VALUE_POLICY_2
    }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicyObjectTNodeEqMatcher> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> {
        &V_TABLE_OBJECT_T_NODE_EQ_MATCHER_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable<MatcherBaseValuePolicyHeapObjectTNodeEqMatcher> for *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*mut Node>> {
        &V_TABLE_HEAP_OBJECT_T_NODE_EQ_MATCHER_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable_10<MatcherBaseValuePolicyI32EqMatcher> for *const i32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const i32, i32>> {
        &V_TABLE_I32_EQ_MATCHER_VALUE_POLICY_2
    }
}

#[cfg(feature = "unittests")]
impl KVTable_10<MatcherBaseValuePolicyI32MatcherInterfacePtr> for *const i32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const i32, i32>> {
        &V_TABLE_I32_MATCHER_INTERFACE_PTR_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable_4<MatcherBaseValuePolicyStringMatcherInterfacePtr> for *const basic_string<i8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTableString> {
        &V_TABLE_STRING_MATCHER_INTERFACE_PTR_VALUE_POLICY
    }
}

#[cfg(feature = "unittests")]
impl KVTable_4<MatcherBaseValuePolicyStr> for *const basic_string<i8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTableString> { &V_TABLE_STR }
}

impl KVTable_4<MatcherBaseValuePolicyStringEqMatcherString> for *const basic_string<i8> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTableString> { &V_TABLE_STRING }
}

#[cfg(feature = "unittests")]
impl KVTable_2<MatcherBaseValuePolicyMutrtcvoid> for *const *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> { &V_TABLE_MUTRTCVOID }
}

#[cfg(feature = "unittests")]
impl KVTable_2<MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_3> for *const *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> {
        &V_TABLE_NODE_PTR_MATCHER_INTERFACE_PTR_VALUE_POLICY_3
    }
}

#[cfg(feature = "unittests")]
impl KVTable_2<MatcherBaseValuePolicyNodePtrEqMatcher_2> for *const *mut Node {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const *mut Node, *mut Node>> {
        &V_TABLE_NODE_PTR_EQ_MATCHER_VALUE_POLICY_2
    }
}

#[cfg(feature = "unittests")]
impl KVTable_8<MatcherBaseValuePolicyF32EqMatcher> for f32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f32>> { &V_TABLE_F32_EQ_MATCHER_VALUE_POLICY }
}

#[cfg(feature = "unittests")]
impl KVTable_8<MatcherBaseValuePolicyF32MatcherInterfacePtr> for f32 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<f32>> { &V_TABLE_F32_MATCHER_INTERFACE_PTR_VALUE_POLICY }
}

#[cfg(feature = "unittests")]
impl KVTable_6<MatcherBaseValuePolicyF64MatcherInterfacePtr> for *const f64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const f64, f64>> {
        &V_TABLE_F64_MATCHER_INTERFACE_PTR_VALUE_POLICY_3
    }
}

#[cfg(feature = "unittests")]
impl KVTable_6<MatcherBaseValuePolicyF64EqMatcher> for *const f64 {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<MatcherBaseVTable<*const f64, f64>> {
        &V_TABLE_F64_EQ_MATCHER_VALUE_POLICY_2
    }
}

pub type MatcherBaseBufferUseCounterFeature = MatcherBaseBuffer<*const pair<UseCounterFeature, i32>>;

pub type MatcherBaseBufferI32 = MatcherBaseBuffer<*const span<i32, *const i32>>;

pub type MatcherBaseBufferStringView = MatcherBaseBuffer<*const basic_string_view<i8, CharTraitsI8>>;

pub type MatcherBaseBufferIdleTask = MatcherBaseBuffer<*const tuple_2<UniquePtrIdleTask, *const SourceLocation>>;

pub type MatcherBaseBufferTask = MatcherBaseBuffer<*const tuple_2<UniquePtrTask, *const SourceLocation>>;

pub type MatcherBaseBufferIsolate = MatcherBaseBuffer<*const tuple_2<*mut Isolate, u32>>;

pub type MatcherBaseBufferNode = MatcherBaseBuffer<*const tuple_2<*mut Node, *mut Node>>;

pub type MatcherBaseBufferU32 = MatcherBaseBuffer<*const BitMask<u32, 16>>;

pub type MatcherBaseBufferStringViewBasicStringView = MatcherBaseBuffer<basic_string_view<i8, CharTraitsI8>>;

pub type MatcherBaseBufferFn = MatcherBaseBuffer<FunctionRef<unsafe fn(usize) -> bool>>;

pub type MatcherBaseValuePolicyEmbedderStackState =
    MatcherBaseValuePolicy<*const EmbedderStackState, EqMatcher<EmbedderStackState>>;

pub type MatcherBaseValuePolicyF64EqMatcher = MatcherBaseValuePolicy<*const f64, EqMatcher<f64>>;

pub type MatcherBaseValuePolicyI32EqMatcher = MatcherBaseValuePolicy<*const i32, EqMatcher<i32>>;

pub type MatcherBaseValuePolicyUseCounterFeaturePairEqMatcher =
    MatcherBaseValuePolicy<*const pair<UseCounterFeature, i32>, EqMatcherUseCounterFeature>;

pub type MatcherBaseValuePolicyStr = MatcherBaseValuePolicy<*const basic_string<i8>, EqMatcher<*const i8>>;

pub type MatcherBaseValuePolicyAnythingMatcherGCConfig =
    MatcherBaseValuePolicy<*const tuple<GCConfig>, AnythingMatcher>;

pub type MatcherBaseValuePolicyAnythingMatcherF64 = MatcherBaseValuePolicy<*const tuple<f64>, AnythingMatcher>;

pub type MatcherBaseValuePolicyAnythingMatcherTask =
    MatcherBaseValuePolicy<*const tuple_2<UniquePtrTask, *const SourceLocation>, AnythingMatcher>;

pub type MatcherBaseValuePolicyAnythingMatcherUsize = MatcherBaseValuePolicy<*const tuple<usize>, AnythingMatcher>;

pub type MatcherBaseValuePolicyAnythingMatcherIsolate =
    MatcherBaseValuePolicy<*const tuple_2<*mut Isolate, u32>, AnythingMatcher>;

pub type MatcherBaseValuePolicyAnythingMatcherIsolate_2 =
    MatcherBaseValuePolicy<*const tuple<*mut Isolate>, AnythingMatcher>;

pub type MatcherBaseValuePolicyAnythingMatcherNode =
    MatcherBaseValuePolicy<*const tuple_2<*mut Node, *mut Node>, AnythingMatcher>;

pub type MatcherBaseValuePolicyAnythingMatcherNode_2 = MatcherBaseValuePolicy<*const tuple<*mut Node>, AnythingMatcher>;

pub type MatcherBaseValuePolicyU8EqMatcher = MatcherBaseValuePolicy<*const u8, EqMatcher<u8>>;

pub type MatcherBaseValuePolicyU32EqMatcherU32 = MatcherBaseValuePolicy<*const u32, EqMatcher<u32>>;

pub type MatcherBaseValuePolicyU32EqMatcherUsize = MatcherBaseValuePolicy<*const usize, EqMatcher<u32>>;

pub type MatcherBaseValuePolicyU16EqMatcher = MatcherBaseValuePolicy<*const u16, EqMatcher<u16>>;

pub type MatcherBaseValuePolicyTryAbortResultEqMatcher =
    MatcherBaseValuePolicy<*const TryAbortResult, EqMatcher<TryAbortResult>>;

pub type MatcherBaseValuePolicyF64EqMatcher_2 = MatcherBaseValuePolicy<f64, EqMatcher<f64>>;

pub type MatcherBaseValuePolicyF32EqMatcher = MatcherBaseValuePolicy<f32, EqMatcher<f32>>;

pub type MatcherBaseValuePolicyI32EqMatcher_2 = MatcherBaseValuePolicy<i32, EqMatcher<i32>>;

pub type MatcherBaseValuePolicyIsize = MatcherBaseValuePolicy<isize, EqMatcher<isize>>;

pub type MatcherBaseValuePolicyU32EqMatcherU32_2 = MatcherBaseValuePolicy<u32, EqMatcher<u32>>;

pub type MatcherBaseValuePolicyUsizeEqMatcher = MatcherBaseValuePolicy<usize, EqMatcher<usize>>;

pub type MatcherBaseValuePolicyIsolate = MatcherBaseValuePolicy<*mut Isolate, EqMatcher<*mut Isolate>>;

pub type MatcherBaseValuePolicyAnythingMatcherObject =
    MatcherBaseValuePolicy<Local<v8_object::Object>, AnythingMatcher>;

pub type MatcherBaseValuePolicySharedArrayBuffer =
    MatcherBaseValuePolicy<Local<SharedArrayBuffer>, EqMatcher<Local<SharedArrayBuffer>>>;

pub type MatcherBaseValuePolicyExternalReference =
    MatcherBaseValuePolicy<ExternalReference, EqMatcher<ExternalReference>>;

pub type MatcherBaseValuePolicyHeapObjectHandleEqMatcher =
    MatcherBaseValuePolicy<Handle<HeapObject>, EqMatcher<Handle<HeapObject>>>;

pub type MatcherBaseValuePolicyMachineRepresentation =
    MatcherBaseValuePolicy<MachineRepresentation, EqMatcher<MachineRepresentation>>;

pub type MatcherBaseValuePolicyMachineType = MatcherBaseValuePolicy<MachineType, EqMatcher<MachineType>>;

pub type MatcherBaseValuePolicyBasicBlockPtrEqMatcher =
    MatcherBaseValuePolicy<*const *mut BasicBlock, EqMatcher<*mut BasicBlock>>;

pub type MatcherBaseValuePolicyContextTNodeEqMatcher = MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Context>>>;

pub type MatcherBaseValuePolicyHeapObjectTNodeEqMatcher =
    MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<HeapObject>>>;

pub type MatcherBaseValuePolicyIntPtrTTNodeEqMatcher = MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<IntPtrT>>>;

pub type MatcherBaseValuePolicyObjectTNodeEqMatcher = MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Object>>>;

pub type MatcherBaseValuePolicyUint32TTNodeEqMatcher = MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Uint32T>>>;

pub type MatcherBaseValuePolicyWord32T = MatcherBaseValuePolicy<*mut Node, EqMatcher<TNode<Word32T>>>;

pub type MatcherBaseValuePolicyNodePtrEqMatcher = MatcherBaseValuePolicy<*mut Node, EqMatcher<*mut Node>>;

pub type MatcherBaseValuePolicyMutrtcvoid = MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut rt::c_void>>;

pub type MatcherBaseValuePolicyNodePtrEqMatcher_2 = MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut Node>>;

pub type MatcherBaseValuePolicyNumberOperationHint =
    MatcherBaseValuePolicy<NumberOperationHint, EqMatcher<NumberOperationHint>>;

pub type MatcherBaseValuePolicyStoreRepresentation =
    MatcherBaseValuePolicy<StoreRepresentation, EqMatcher<StoreRepresentation>>;

pub trait Get<T, U, M>: Sized {
    unsafe fn get(m: *const MatcherBase<T, U>) -> *const M;
}

impl<T: Copy, U: Copy, M: Copy> Get<T, U, M> for MatcherBaseValuePolicy<T, M> {
    #[inline(always)]
    unsafe fn get(m: *const MatcherBase<T, U>) -> *const M { MatcherBaseValuePolicy::<T, M>::get::<U>(m) }
}

pub trait Init<T, U, M>: Sized {
    unsafe fn init(m: *mut MatcherBase<T, U>, impl_: M);
}

impl<T: Copy, V: Copy, U: Copy> Init<T, V, EqMatcher<U>> for MatcherBaseValuePolicy<T, EqMatcher<U>> {
    #[inline(always)]
    unsafe fn init(m: *mut MatcherBase<T, V>, impl_: EqMatcher<U>) {
        MatcherBaseValuePolicy::<T, EqMatcher<U>>::init::<V>(m, impl_)
    }
}

impl<T: Copy, U: Copy> Init<T, U, AnythingMatcher> for MatcherBaseValuePolicy<T, AnythingMatcher> {
    #[inline(always)]
    unsafe fn init(m: *mut MatcherBase<T, U>, impl_: AnythingMatcher) {
        MatcherBaseValuePolicy::<T, AnythingMatcher>::init_anything_matcher::<U>(m, impl_)
    }
}

pub type MatcherBaseValuePolicyStringEqMatcherString =
    MatcherBaseValuePolicyEqMatcher<*const basic_string<i8>, EqMatcher<basic_string<i8>>>;

pub type MatcherBaseValuePolicyStringEqMatcherStringView =
    MatcherBaseValuePolicyEqMatcher<*const basic_string_view<i8, CharTraitsI8>, EqMatcher<basic_string<i8>>>;

pub type MatcherBaseValuePolicyStringEqMatcherStringBasicString =
    MatcherBaseValuePolicyEqMatcher<basic_string<i8>, EqMatcher<basic_string<i8>>>;

pub type MatcherBaseValuePolicyStringEqMatcherStringViewBasicStringView =
    MatcherBaseValuePolicyEqMatcher<basic_string_view<i8, CharTraitsI8>, EqMatcher<basic_string<i8>>>;

pub type MatcherBaseValuePolicyFieldAccess = MatcherBaseValuePolicyEqMatcher<FieldAccess, EqMatcher<FieldAccess>>;

impl<T: Copy, V: Copy, U: Copy> Get<T, V, EqMatcher<U>> for MatcherBaseValuePolicyEqMatcher<T, EqMatcher<U>> {
    #[inline(always)]
    unsafe fn get(m: *const MatcherBase<T, V>) -> *const EqMatcher<U> {
        MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<U>>::get::<V>(m)
    }
}

pub trait Init_3<T, U, V, Arg>: Sized {
    unsafe fn init(m: *mut MatcherBase<T, U>, arg: V);
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Init_3<T, U, V, W>
    for MatcherBaseValuePolicyEqMatcher<T, EqMatcher<basic_string<i8>>>
where
    SharedPayloadStringEqMatcher: Construct_6<V>,
{
    #[inline(always)]
    unsafe fn init(m: *mut MatcherBase<T, U>, arg: V) {
        MatcherBaseValuePolicyEqMatcher::<T, EqMatcher<basic_string<i8>>>::init::<U, V>(m, arg)
    }
}

#[cfg(feature = "unittests")]
impl Init_3<FieldAccess, FieldAccess, *mut EqMatcher<FieldAccess>, EqMatcher<FieldAccess>>
    for MatcherBaseValuePolicyFieldAccess
{
    #[inline(always)]
    unsafe fn init(m: *mut MatcherBase<FieldAccess>, arg: *mut EqMatcher<FieldAccess>) {
        MatcherBaseValuePolicyFieldAccess::init_field_access(m, arg)
    }
}

pub type MatcherBaseValuePolicyI8 =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const *mut i8, *const MatcherInterfaceVtable<*const *mut i8>>;

pub type MatcherBaseValuePolicyF64MatcherInterfacePtr =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const f64, *const MatcherInterfaceVtable<*const f64>>;

pub type MatcherBaseValuePolicyI32MatcherInterfacePtr =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const i32, *const MatcherInterfaceVtable<*const i32>>;

#[cfg(feature = "unittests")]
pub type MatcherBaseValuePolicyUseCounterFeatureMapMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const MapI32UseCounterFeature,
    *const MatcherInterfaceVtable<*const MapI32UseCounterFeature>,
>;

pub type MatcherBaseValuePolicyI32SpanMatcherInterfacePtr =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const span<i32, *const i32>, *const MatcherInterfaceI32>;

pub type MatcherBaseValuePolicyI32SpanMatcherInterfacePtr_2 =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const span<i32>, *const MatcherInterfaceVtable<*const span<i32>>>;

pub type MatcherBaseValuePolicyStringMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const basic_string<i8>,
    *const MatcherInterfaceVtable<*const basic_string<i8>>,
>;

pub type MatcherBaseValuePolicyTask = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const UniquePtrTask,
    *const MatcherInterfaceVtable<*const UniquePtrTask>,
>;

pub type MatcherBaseValuePolicyStringUnorderedSetMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const UnorderedSetString,
    *const MatcherInterfaceVtable<*const UnorderedSetString>,
>;

pub type MatcherBaseValuePolicyI32VectorMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const VectorI32Allocator,
    *const MatcherInterfaceVtable<*const VectorI32Allocator>,
>;

pub type MatcherBaseValuePolicyStringVectorMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const VectorStringAllocator,
    *const MatcherInterfaceVtable<*const VectorStringAllocator>,
>;

pub type MatcherBaseValuePolicyU8VectorMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const VectorWasmType,
    *const MatcherInterfaceVtable<*const VectorWasmType>,
>;

pub type MatcherBaseValuePolicyU16VectorMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const VectorU16Allocator,
    *const MatcherInterfaceVtable<*const VectorU16Allocator>,
>;

pub type MatcherBaseValuePolicyU32ArrayMatcherInterfacePtr =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const [u32; 4], *const MatcherInterfaceVtable<*const [u32; 4]>>;

pub type MatcherBaseValuePolicyValue =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const Local<Value>, *const MatcherInterfaceVtable<*const Local<Value>>>;

pub type MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_2 = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const ConstVector<i32>,
    *const MatcherInterfaceVtable<*const ConstVector<i32>>,
>;

pub type MatcherBaseValuePolicyI32VectorMatcherInterfacePtr_3 =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const Vector<i32>, *const MatcherInterfaceVtable<*const Vector<i32>>>;

pub type MatcherBaseValuePolicyContextTNodeMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const TNode<Context>,
    *const MatcherInterfaceVtable<*const TNode<Context>>,
>;

pub type MatcherBaseValuePolicyInt32T = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const TNode<Int32T>,
    *const MatcherInterfaceVtable<*const TNode<Int32T>>,
>;

pub type MatcherBaseValuePolicyIntPtrTTNodeMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const TNode<IntPtrT>,
    *const MatcherInterfaceVtable<*const TNode<IntPtrT>>,
>;

pub type MatcherBaseValuePolicyObjectTNodeMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const TNode<Object>,
    *const MatcherInterfaceVtable<*const TNode<Object>>,
>;

pub type MatcherBaseValuePolicySmi =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const TNode<Smi>, *const MatcherInterfaceVtable<*const TNode<Smi>>>;

pub type MatcherBaseValuePolicyUint32TTNodeMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const TNode<Uint32T>,
    *const MatcherInterfaceVtable<*const TNode<Uint32T>>,
>;

pub type MatcherBaseValuePolicyUintPtrT = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const TNode<UintPtrT>,
    *const MatcherInterfaceVtable<*const TNode<UintPtrT>>,
>;

pub type MatcherBaseValuePolicyTryAbortResultMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const TryAbortResult,
    *const MatcherInterfaceVtable<*const TryAbortResult>,
>;

pub type MatcherBaseValuePolicyBasicBlockPtrZoneVectorMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const ZoneVector<*mut BasicBlock>,
    *const MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>,
>;

pub type MatcherBaseValuePolicyNodePtrZoneVectorMatcherInterfacePtr = MatcherBaseValuePolicyMatcherInterfacePtr<
    *const ZoneVector<*mut Node>,
    *const MatcherInterfaceVtable<*const ZoneVector<*mut Node>>,
>;

pub type MatcherBaseValuePolicyBasicBlockMatcherInterfacePtr =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const BasicBlock, *const MatcherInterfaceVtable<*const BasicBlock>>;

pub type MatcherBaseValuePolicyNodeInputs =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const NodeInputs, *const MatcherInterfaceVtable<*const NodeInputs>>;

pub type MatcherBaseValuePolicyNodeUses =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const NodeUses, *const MatcherInterfaceVtable<*const NodeUses>>;

pub type MatcherBaseValuePolicyU32BitMaskMatcherInterfacePtr =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const BitMask<u32, 16>, *const MatcherInterfaceU32>;

pub type MatcherBaseValuePolicyUsizeBitMaskMatcherInterfacePtr =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const BitMaskUsize, *const MatcherInterfaceVtable<*const BitMaskUsize>>;

pub type MatcherBaseValuePolicyStatus =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const Status, *const MatcherInterfaceVtable<*const Status>>;

pub type MatcherBaseValuePolicyGCConfig =
    MatcherBaseValuePolicyMatcherInterfacePtr<GCConfig, *const MatcherInterfaceVtable<*const GCConfig>>;

pub type MatcherBaseValuePolicyF64MatcherInterfacePtr_2 =
    MatcherBaseValuePolicyMatcherInterfacePtr<f64, *const MatcherInterfaceVtable<*const f64>>;

pub type MatcherBaseValuePolicyF64MatcherInterfacePtr_3 =
    MatcherBaseValuePolicyMatcherInterfacePtr<f64, *const MatcherInterfaceVtable<f64>>;

pub type MatcherBaseValuePolicyF32MatcherInterfacePtr =
    MatcherBaseValuePolicyMatcherInterfacePtr<f32, *const MatcherInterfaceVtable<*const f32>>;

pub type MatcherBaseValuePolicyNodePtrMatcherInterfacePtr =
    MatcherBaseValuePolicyMatcherInterfacePtr<*mut Node, *const MatcherInterfaceVtable<*mut Node>>;

pub type MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_2 =
    MatcherBaseValuePolicyMatcherInterfacePtr<*mut Node, *const MatcherInterfaceVtable<*const *mut Node>>;

pub type MatcherBaseValuePolicyNodePtrMatcherInterfacePtr_3 =
    MatcherBaseValuePolicyMatcherInterfacePtr<*const *mut Node, *const MatcherInterfaceVtable<*const *mut Node>>;

pub type MatcherBaseValuePolicyStatus_2 =
    MatcherBaseValuePolicyMatcherInterfacePtr<Status, *const MatcherInterfaceVtable<Status>>;

#[cfg(feature = "unittests")]
impl<T: Copy, V: Copy, U: Copy> Init<T, V, *const MatcherInterfaceVtable<U>>
    for MatcherBaseValuePolicyMatcherInterfacePtr<T, *const MatcherInterfaceVtable<U>>
where
    ConstUniquePtr<MatcherInterfaceVtable<U>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn init(m: *mut MatcherBase<T, V>, impl_: *const MatcherInterfaceVtable<U>) {
        MatcherBaseValuePolicyMatcherInterfacePtr::<T, *const MatcherInterfaceVtable<U>>::init::<V>(m, impl_)
    }
}

pub trait Init_2<T, M, U>: Sized {
    unsafe fn init(this: *mut Self, m: T);
}

impl<V: Copy, T: Copy, T_2: Copy, U: Copy, W: Copy> Init_2<*mut V, T, W> for MatcherBase<T_2, U>
where
    Self: GetVTable<T_2, U, W>,
    W: Init<T_2, U, V>,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, m: *mut V) { MatcherBase::<T_2, U>::init::<V, W>(this, m) }
}

impl<V: Copy, T: Copy, U: Copy> Init_2<*const V, *const V, ()> for MatcherBase<T, U>
where
    Self: GetVTable<T, U, MatcherBaseValuePolicy<T, V>>,
    MatcherBaseValuePolicy<T, V>: Init<T, U, V>,
{
    #[inline(always)]
    unsafe fn init(this: *mut Self, m: *const V) { MatcherBase::<T, U>::init_2::<V>(this, m) }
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
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase::<A0, T>::assign_move(this as *mut MatcherBase<A0, T>, p1 as *mut MatcherBase<A0, T>);
        this
    }
}

pub type MatcherUseCounterFeature = Matcher<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherI32Span = Matcher<*const span<i32, *const i32>, span<i32, *const i32>>;

pub type MatcherI32Span_2 = Matcher<*const span<i32>, span<i32>>;

pub type MatcherEmbedderStackState = Matcher<*const tuple<EmbedderStackState>, tuple<EmbedderStackState>>;

impl<T: Copy> Matcher<*const T, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        MatcherBase<*const T, T>: Destroy_2,
    {
        <MatcherBase<*const T, T> as Destroy_2>::destroy(this as *mut MatcherBase<*const T, T>);
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

pub type MatcherGCConfig = Matcher<*const tuple<GCConfig>, tuple<GCConfig>>;

pub type MatcherF64 = Matcher<*const tuple<f64>, tuple<f64>>;

pub type MatcherIdleTask = Matcher<
    *const tuple_2<UniquePtrIdleTask, *const SourceLocation>,
    tuple_2<UniquePtrIdleTask, *const SourceLocation>,
>;

pub type MatcherTask =
    Matcher<*const tuple_2<UniquePtrTask, *const SourceLocation>, tuple_2<UniquePtrTask, *const SourceLocation>>;

pub type MatcherUsize = Matcher<*const tuple<usize>, tuple<usize>>;

pub type MatcherIsolate = Matcher<*const tuple_2<*mut Isolate, u32>, tuple_2<*mut Isolate, u32>>;

pub type MatcherIsolate_2 = Matcher<*const tuple<*mut Isolate>, tuple<*mut Isolate>>;

pub type MatcherNodePtrTuple = Matcher<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherNodePtrTuple_2 = Matcher<*const tuple<*mut Node>, tuple<*mut Node>>;

pub type MatcherU32Array = Matcher<*const [u32; 4], [u32; 4]>;

pub type MatcherValue = Matcher<*const Local<Value>, Local<Value>>;

pub type MatcherI32Vector = Matcher<*const ConstVector<i32>, ConstVector<i32>>;

pub type MatcherI32Vector_2 = Matcher<*const Vector<i32>, Vector<i32>>;

pub type MatcherContext = Matcher<*const TNode<Context>, TNode<Context>>;

pub type MatcherInt32T = Matcher<*const TNode<Int32T>, TNode<Int32T>>;

pub type MatcherIntPtrT = Matcher<*const TNode<IntPtrT>, TNode<IntPtrT>>;

pub type MatcherObject = Matcher<*const TNode<Object>, TNode<Object>>;

pub type MatcherSmi = Matcher<*const TNode<Smi>, TNode<Smi>>;

pub type MatcherUint32T = Matcher<*const TNode<Uint32T>, TNode<Uint32T>>;

pub type MatcherUintPtrT = Matcher<*const TNode<UintPtrT>, TNode<UintPtrT>>;

pub type MatcherBasicBlock = Matcher<*const ZoneVector<*mut BasicBlock>, ZoneVector<*mut BasicBlock>>;

pub type MatcherNodePtrZoneVector = Matcher<*const ZoneVector<*mut Node>, ZoneVector<*mut Node>>;

pub type MatcherU32BitMask = Matcher<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub type MatcherFn = Matcher<FunctionRef<unsafe fn(usize) -> bool>>;

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<*const i32, i32>, false, (), (), (), false> for Matcher<*const i32, i32> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { Matcher::<*const i32, i32>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*const i32, i32>, false, (), (), (), false> for Matcher<*const i32, i32> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Matcher::<*const i32, i32>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut MatcherUseCounterFeature, false, (), (), (), false> for MatcherUseCounterFeature {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { MatcherUseCounterFeature::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherEmbedderStackState {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherEmbedderStackState::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherIdleTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherIdleTask::destroy(this) }
}

impl<T: Copy, U: Copy, V: Copy> Destroy for Matcher<*const tuple_3<T, U, V>, tuple_3<T, U, V>>
where
    MatcherBase<*const tuple_3<T, U, V>, tuple_3<T, U, V>>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Matcher::<*const tuple_3<T, U, V>, tuple_3<T, U, V>>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for Matcher<*const TupleFn, TupleFn> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Matcher::<*const TupleFn, TupleFn>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherGCConfig {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherGCConfig::destroy_gc_config_tuple(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherF64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherF64::destroy_f64_tuple(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherTask {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherTask::destroy_task_unique_ptr_tuple(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherUsize::destroy_usize_tuple(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherIsolate {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherIsolate::destroy_isolate_ptr_tuple(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for Matcher<*const TupleObjectLocal, TupleObjectLocal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        Matcher::<*const TupleObjectLocal, TupleObjectLocal>::destroy_isolate_ptr_tuple(this)
    }
}

#[cfg(feature = "unittests")]
impl Destroy for Matcher<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        Matcher::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::destroy_isolate_ptr_tuple(this)
    }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherIsolate_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherIsolate_2::destroy_isolate_ptr_tuple(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for Matcher<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        Matcher::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::destroy_node_ptr_tuple(this)
    }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherNodePtrTuple {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherNodePtrTuple::destroy_node_ptr_tuple(this) }
}

#[cfg(feature = "unittests")]
impl Destroy for MatcherNodePtrTuple_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherNodePtrTuple_2::destroy_node_ptr_tuple(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<*const u8, u8>, false, (), (), (), false> for Matcher<*const u8, u8> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { Matcher::<*const u8, u8>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*const u8, u8>, false, (), (), (), false> for Matcher<*const u8, u8> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Matcher::<*const u8, u8>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<*const u32, u32>, false, (), (), (), false> for Matcher<*const u32, u32> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { Matcher::<*const u32, u32>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*const u32, u32>, false, (), (), (), false> for Matcher<*const u32, u32> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Matcher::<*const u32, u32>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*const u16, u16>, false, (), (), (), false> for Matcher<*const u16, u16> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Matcher::<*const u16, u16>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<*const SourceLocation, SourceLocation>, false, (), (), (), false>
    for Matcher<*const SourceLocation, SourceLocation>
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { Matcher::<*const SourceLocation, SourceLocation>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*const SourceLocation, SourceLocation>, false, (), (), (), false>
    for Matcher<*const SourceLocation, SourceLocation>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Matcher::<*const SourceLocation, SourceLocation>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<*const SourceLocation, SourceLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        Matcher::<*const SourceLocation, SourceLocation>::destroy_source_location(this)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*const TryAbortResult, TryAbortResult>, false, (), (), (), false>
    for Matcher<*const TryAbortResult, TryAbortResult>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Matcher::<*const TryAbortResult, TryAbortResult>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<EmbedderStackState>, false, (), (), (), false>
    for Matcher<EmbedderStackState>
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<EmbedderStackState>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<EmbedderStackState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<EmbedderStackState>>::destroy_embedder_stack_state(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<GCConfig>, false, (), (), (), false> for Matcher<GCConfig> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<GCConfig>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<GCConfig>, false, (), (), (), false> for Matcher<GCConfig> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<GCConfig>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<GCConfig> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<GCConfig>>::destroy_gc_config(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<f64>, false, (), (), (), false> for Matcher<f64> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<f64>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<f64>, false, (), (), (), false> for Matcher<f64> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<f64>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<f64>>::destroy_f64(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<UniquePtrIdleTask>, false, (), (), (), false> for Matcher<UniquePtrIdleTask> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<UniquePtrIdleTask>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<UniquePtrIdleTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<UniquePtrIdleTask>>::destroy_idle_task(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<UniquePtrTask>, false, (), (), (), false> for Matcher<UniquePtrTask> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<UniquePtrTask>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<UniquePtrTask>, false, (), (), (), false> for Matcher<UniquePtrTask> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<UniquePtrTask>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<UniquePtrTask> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<UniquePtrTask>>::destroy_task_unique_ptr(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<u32>, false, (), (), (), false> for Matcher<u32> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<u32>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<u32>, false, (), (), (), false> for Matcher<u32> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<u32>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<u32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<u32>>::destroy_u32(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<usize>, false, (), (), (), false> for Matcher<usize> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<usize>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<usize>, false, (), (), (), false> for Matcher<usize> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<usize>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<usize>>::destroy_usize(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<*mut Isolate>, false, (), (), (), false> for Matcher<*mut Isolate> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<*mut Isolate>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*mut Isolate>, false, (), (), (), false> for Matcher<*mut Isolate> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<*mut Isolate>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<*mut Isolate> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<*mut Isolate>>::destroy_isolate_ptr(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<Local<v8_object::Object>>, false, (), (), (), false>
    for Matcher<Local<v8_object::Object>>
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<Local<v8_object::Object>>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<Local<v8_object::Object>>, false, (), (), (), false>
    for Matcher<Local<v8_object::Object>>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<Local<v8_object::Object>>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<Local<v8_object::Object>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<Local<v8_object::Object>>>::destroy_object_local(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<Local<SharedArrayBuffer>>, false, (), (), (), false>
    for Matcher<Local<SharedArrayBuffer>>
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<Local<SharedArrayBuffer>>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<Local<SharedArrayBuffer>>, false, (), (), (), false>
    for Matcher<Local<SharedArrayBuffer>>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<Local<SharedArrayBuffer>>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<Local<SharedArrayBuffer>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<Local<SharedArrayBuffer>>>::destroy_shared_array_buffer(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const MatcherFn, false, (), (), (), false> for MatcherFn {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { MatcherFn::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for MatcherFn {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatcherFn::destroy_fn(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<*const *mut BasicBlock, *mut BasicBlock>, false, (), (), (), false>
    for Matcher<*const *mut BasicBlock, *mut BasicBlock>
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { Matcher::<*const *mut BasicBlock, *mut BasicBlock>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>, false, (), (), (), false>
    for Matcher<*const *mut BasicBlock, *mut BasicBlock>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Matcher::<*const *mut BasicBlock, *mut BasicBlock>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<*mut Node>, false, (), (), (), false> for Matcher<*mut Node> {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { <Matcher<*mut Node>>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*mut Node>, false, (), (), (), false> for Matcher<*mut Node> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<*mut Node>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<*mut Node> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<*mut Node>>::destroy_node_ptr(this) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const Matcher<*const *mut Node, *mut Node>, false, (), (), (), false>
    for Matcher<*const *mut Node, *mut Node>
{
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { Matcher::<*const *mut Node, *mut Node>::new_copy(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<*const *mut Node, *mut Node>, false, (), (), (), false>
    for Matcher<*const *mut Node, *mut Node>
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { Matcher::<*const *mut Node, *mut Node>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut Matcher<Status>, false, (), (), (), false> for Matcher<Status> {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { <Matcher<Status>>::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for Matcher<Status> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <Matcher<Status>>::destroy_status(this) }
}

impl Matcher<*mut Isolate> {
    /// NOLINT
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy, U: Copy>(this: *mut Self, m: T)
    where
        MatcherBase<*mut Isolate>: Init_2<T, M, U>,
    {
        <MatcherBase<*mut Isolate>>::construct_from_m::<T, M, U>(this as *mut MatcherBase<*mut Isolate>, m);
        (*this).base.base.vptr = &raw const MATCHER_ISOLATE_PTR_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy, U: Copy>(this: *mut Self, m: T)
    where
        MatcherBase<*mut Node>: Init_2<T, M, U>,
    {
        <MatcherBase<*mut Node>>::construct_from_m::<T, M, U>(this as *mut MatcherBase<*mut Node>, m);
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_VTABLE.0.0.slots as *const rt::Table;
    }
}

impl Matcher<*const *mut Node, *mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_m<T: Copy>(this: *mut Self, m: *mut EqMatcher<*mut T>)
    where
        *const *mut Node: KVTable_2<MatcherBaseValuePolicy<*const *mut Node, EqMatcher<*mut T>>>,
    {
        MatcherBase::<*const *mut Node, *mut Node>::construct_from_m_eq_matcher_move::<T>(
            this as *mut MatcherBase<*const *mut Node, *mut Node>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_NODE_PTR_2_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_2<A0, T = A0> {
    pub destroy: unsafe fn(*mut Matcher<A0, T>),
    pub delete: unsafe fn(*mut Matcher<A0, T>),
    pub describe_to: unsafe fn(*const Matcher<A0, T>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const Matcher<A0, T>, *mut basic_ostream),
    pub _of: std::marker::PhantomData<A0>,
}

pub type MatcherVtableUseCounterFeature = Matcher_2<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherVtableI32Span = Matcher_2<*const span<i32, *const i32>, span<i32, *const i32>>;

pub type MatcherVtableI32Span_2 = Matcher_2<*const span<i32>, span<i32>>;

pub type MatcherVtableGCConfig = Matcher_2<*const tuple<GCConfig>, tuple<GCConfig>>;

pub type MatcherVtableF64 = Matcher_2<*const tuple<f64>, tuple<f64>>;

pub type MatcherVtableTask =
    Matcher_2<*const tuple_2<UniquePtrTask, *const SourceLocation>, tuple_2<UniquePtrTask, *const SourceLocation>>;

pub type MatcherVtableUsize = Matcher_2<*const tuple<usize>, tuple<usize>>;

pub type MatcherVtableIsolate = Matcher_2<*const tuple_2<*mut Isolate, u32>, tuple_2<*mut Isolate, u32>>;

pub type MatcherVtableIsolate_2 = Matcher_2<*const tuple<*mut Isolate>, tuple<*mut Isolate>>;

pub type MatcherVtableNodePtrTuple = Matcher_2<*const tuple_2<*mut Node, *mut Node>, tuple_2<*mut Node, *mut Node>>;

pub type MatcherVtableNodePtrTuple_2 = Matcher_2<*const tuple<*mut Node>, tuple<*mut Node>>;

pub type MatcherVtableU32Array = Matcher_2<*const [u32; 4], [u32; 4]>;

pub type MatcherVtableValue = Matcher_2<*const Local<Value>, Local<Value>>;

pub type MatcherVtableI32Vector = Matcher_2<*const ConstVector<i32>, ConstVector<i32>>;

pub type MatcherVtableI32Vector_2 = Matcher_2<*const Vector<i32>, Vector<i32>>;

pub type MatcherVtableContext = Matcher_2<*const TNode<Context>, TNode<Context>>;

pub type MatcherVtableInt32T = Matcher_2<*const TNode<Int32T>, TNode<Int32T>>;

pub type MatcherVtableIntPtrT = Matcher_2<*const TNode<IntPtrT>, TNode<IntPtrT>>;

pub type MatcherVtableObject = Matcher_2<*const TNode<Object>, TNode<Object>>;

pub type MatcherVtableSmi = Matcher_2<*const TNode<Smi>, TNode<Smi>>;

pub type MatcherVtableUint32T = Matcher_2<*const TNode<Uint32T>, TNode<Uint32T>>;

pub type MatcherVtableUintPtrT = Matcher_2<*const TNode<UintPtrT>, TNode<UintPtrT>>;

pub type MatcherVtableBasicBlock = Matcher_2<*const ZoneVector<*mut BasicBlock>, ZoneVector<*mut BasicBlock>>;

pub type MatcherVtableNodePtrZoneVector = Matcher_2<*const ZoneVector<*mut Node>, ZoneVector<*mut Node>>;

pub type MatcherVtableU32BitMask = Matcher_2<*const BitMask<u32, 16>, BitMask<u32, 16>>;

pub type MatcherVtableFn = Matcher_2<FunctionRef<unsafe fn(usize) -> bool>>;

pub trait Construct_7<T>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const T>);
}

pub trait Construct_3<T>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const T>);
}

#[cfg(feature = "unittests")]
impl Construct_7<f64> for Matcher<*const f64, f64> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const f64>) {
        Matcher::<*const f64, f64>::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_7<Local<Value>> for MatcherValue {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const Local<Value>>) {
        MatcherValue::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<TNode<Context>> for MatcherContext {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Context>>) {
        MatcherContext::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<TNode<Int32T>> for MatcherInt32T {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Int32T>>) {
        MatcherInt32T::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<TNode<IntPtrT>> for MatcherIntPtrT {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<IntPtrT>>) {
        MatcherIntPtrT::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<TNode<Object>> for MatcherObject {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Object>>) {
        MatcherObject::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<TNode<Smi>> for MatcherSmi {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Smi>>) {
        MatcherSmi::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<TNode<Uint32T>> for MatcherUint32T {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<Uint32T>>) {
        MatcherUint32T::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<TNode<UintPtrT>> for MatcherUintPtrT {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const TNode<UintPtrT>>) {
        MatcherUintPtrT::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<Status> for Matcher<*const Status, Status> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const Status>) {
        Matcher::<*const Status, Status>::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_7<f64> for Matcher<f64> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const f64>) {
        <Matcher<f64>>::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_7<f32> for Matcher<f32> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const f32>) {
        <Matcher<f32>>::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3<*mut Node> for Matcher<*const *mut Node, *mut Node> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const *mut Node>) {
        Matcher::<*const *mut Node, *mut Node>::construct(this, impl_)
    }
}

pub trait Construct_8<A0>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<A0>);
}

#[cfg(feature = "unittests")]
impl Construct_8<f64> for Matcher<f64> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<f64>) {
        <Matcher<f64>>::construct_2(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_8<*mut Node> for Matcher<*mut Node> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*mut Node>) {
        <Matcher<*mut Node>>::construct_2(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_8<Status> for Matcher<Status> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<Status>) {
        <Matcher<Status>>::construct(this, impl_)
    }
}

pub trait Construct<T, M, U>: Sized {
    unsafe fn construct(this: *mut Self, m: T);
}

pub trait Construct_9<T, M>: Sized {
    unsafe fn construct(this: *mut Self, m: T);
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for Matcher<*const tuple_5, tuple_5> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) {
        Matcher::<*const tuple_5, tuple_5>::construct_from_m(this, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for MatcherGCConfig {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) { MatcherGCConfig::construct_from_m(this, m) }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for MatcherF64 {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) { MatcherF64::construct_from_m(this, m) }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for MatcherTask {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) { MatcherTask::construct_from_m(this, m) }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for MatcherUsize {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) { MatcherUsize::construct_from_m(this, m) }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for MatcherIsolate {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) { MatcherIsolate::construct_from_m(this, m) }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()>
    for Matcher<*const TupleObjectLocal, TupleObjectLocal>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) {
        Matcher::<*const TupleObjectLocal, TupleObjectLocal>::construct_from_m(this, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()>
    for Matcher<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) {
        Matcher::<*const TupleSharedArrayBufferLocal, TupleSharedArrayBufferLocal>::construct_from_m(this, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for MatcherIsolate_2 {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) { MatcherIsolate_2::construct_from_m(this, m) }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()>
    for Matcher<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) {
        Matcher::<*const TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_3>::construct_from_m(this, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for MatcherNodePtrTuple {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) { MatcherNodePtrTuple::construct_from_m(this, m) }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for MatcherNodePtrTuple_2 {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) { MatcherNodePtrTuple_2::construct_from_m(this, m) }
}

#[cfg(feature = "unittests")]
impl Construct_9<*const EqMatcher<u32>, *const EqMatcher<u32>> for Matcher<*const usize, usize> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const EqMatcher<u32>) {
        Matcher::<*const usize, usize>::construct_from_m(this, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct_9<*const EqMatcher<TryAbortResult>, *const EqMatcher<TryAbortResult>>
    for Matcher<*const TryAbortResult, TryAbortResult>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const EqMatcher<TryAbortResult>) {
        Matcher::<*const TryAbortResult, TryAbortResult>::construct_from_m(this, m)
    }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for Matcher<GCConfig> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) { <Matcher<GCConfig>>::construct_from_m(this, m) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, M: Copy, U: Copy> Construct<T, M, U> for Matcher<*mut Isolate>
where
    MatcherBase<*mut Isolate>: Init_2<T, M, U>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: T) { <Matcher<*mut Isolate>>::construct_from_m::<T, M, U>(this, m) }
}

#[cfg(feature = "unittests")]
impl Construct<*const AnythingMatcher, *const AnythingMatcher, ()> for Matcher<Local<v8_object::Object>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: *const AnythingMatcher) {
        <Matcher<Local<v8_object::Object>>>::construct_from_m(this, m)
    }
}

/// The following two specializations allow the user to write str
/// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string
/// matcher is expected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherString {
    pub base: MatcherBaseString,
}

impl MatcherString {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        let mut this = Self { base: MatcherBaseString::new_copy(p1 as *const MatcherBaseString) };
        this.base.base.vptr = &raw const MATCHER_STRING_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        let mut this = Self { base: MatcherBaseString::new_move(p1 as *mut MatcherBaseString) };
        this.base.base.vptr = &raw const MATCHER_STRING_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBaseString::assign_move(this as *mut MatcherBaseString, p1 as *mut MatcherBaseString);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MatcherBaseString::destroy(this as *mut MatcherBaseString); }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*const MatcherString, false, (), (), (), false> for MatcherString {
    #[inline(always)]
    unsafe fn new(p1: *const Self) -> Self { MatcherString::new_copy(p1) }
}

impl modules_fuzztest::New<*mut MatcherString, false, (), (), (), false> for MatcherString {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { MatcherString::new_move(p1) }
}

impl MatcherString {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct(this: *mut Self, impl_: *const MatcherInterfaceVtable<*const basic_string<i8>>) {
        MatcherBaseString::construct(this as *mut MatcherBaseString, impl_);
        (*this).base.base.vptr = &raw const MATCHER_STRING_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn construct_from_m<T: Copy, M: Copy>(this: *mut Self, m: T)
    where
        MatcherBaseString: Construct_5<T, M>,
    {
        <MatcherBaseString as Construct_5<T, M>>::construct(this as *mut MatcherBaseString, m);
        (*this).base.base.vptr = &raw const MATCHER_STRING_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringVtable {
    pub destroy: unsafe fn(*mut MatcherString),
    pub delete: unsafe fn(*mut MatcherString),
    pub describe_to: unsafe fn(*const MatcherString, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const MatcherString, *mut basic_ostream),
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
        describe_to: |p0, p1| unsafe { MatcherBaseString::describe_to(p0 as *const MatcherBaseString, p1) },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseString::describe_negation_to(p0 as *const MatcherBaseString, p1)
        },
    },
},));

impl<T: Copy, M: Copy> Construct_9<T, M> for MatcherString
where
    MatcherBaseString: Construct_5<T, M>,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, m: T) { MatcherString::construct_from_m::<T, M>(this, m) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringBasicString {
    pub base: MatcherBase<basic_string<i8>>,
}

impl MatcherStringBasicString {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        <MatcherBase<basic_string<i8>>>::assign_move(
            this as *mut MatcherBase<basic_string<i8>>,
            p1 as *mut MatcherBase<basic_string<i8>>,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <MatcherBase<basic_string<i8>>>::destroy(this as *mut MatcherBase<basic_string<i8>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut EqMatcher<basic_string<i8>>) {
        <MatcherBase<basic_string<i8>>>::construct_from_m_string_basic_string(
            this as *mut MatcherBase<basic_string<i8>>,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_STRING_BASIC_STRING_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringBasicStringVtable {
    pub destroy: unsafe fn(*mut MatcherStringBasicString),
    pub delete: unsafe fn(*mut MatcherStringBasicString),
    pub describe_to: unsafe fn(*const MatcherStringBasicString, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const MatcherStringBasicString, *mut basic_ostream),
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
            describe_to: |p0, p1| unsafe {
                <MatcherBase<basic_string<i8>>>::describe_to(p0 as *const MatcherBase<basic_string<i8>>, p1)
            },
            describe_negation_to: |p0, p1| unsafe {
                <MatcherBase<basic_string<i8>>>::describe_negation_to(p0 as *const MatcherBase<basic_string<i8>>, p1)
            },
        },
    },));

/// The following two specializations allow the user to write str
/// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string_view
/// matcher is expected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringView {
    pub base: MatcherBaseStringView,
}

impl MatcherStringView {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBaseStringView::assign_move(this as *mut MatcherBaseStringView, p1 as *mut MatcherBaseStringView);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MatcherBaseStringView::destroy(this as *mut MatcherBaseStringView); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut EqMatcher<basic_string<i8>>) {
        MatcherBaseStringView::construct_from_m_string_view(this as *mut MatcherBaseStringView, m);
        (*this).base.base.vptr = &raw const MATCHER_STRING_VIEW_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringViewVtable {
    pub destroy: unsafe fn(*mut MatcherStringView),
    pub delete: unsafe fn(*mut MatcherStringView),
    pub describe_to: unsafe fn(*const MatcherStringView, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const MatcherStringView, *mut basic_ostream),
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
            describe_to: |p0, p1| unsafe { MatcherBaseStringView::describe_to(p0 as *const MatcherBaseStringView, p1) },
            describe_negation_to: |p0, p1| unsafe {
                MatcherBaseStringView::describe_negation_to(p0 as *const MatcherBaseStringView, p1)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringViewBasicStringView {
    pub base: MatcherBaseStringViewBasicStringView,
}

impl MatcherStringViewBasicStringView {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBaseStringViewBasicStringView::assign_move(
            this as *mut MatcherBaseStringViewBasicStringView,
            p1 as *mut MatcherBaseStringViewBasicStringView,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherBaseStringViewBasicStringView::destroy(this as *mut MatcherBaseStringViewBasicStringView);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut EqMatcher<basic_string<i8>>) {
        MatcherBaseStringViewBasicStringView::construct_from_m_string_view_basic_string_view(
            this as *mut MatcherBaseStringViewBasicStringView,
            m,
        );
        (*this).base.base.vptr = &raw const MATCHER_STRING_VIEW_BASIC_STRING_VIEW_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherStringViewBasicStringViewVtable {
    pub destroy: unsafe fn(*mut MatcherStringViewBasicStringView),
    pub delete: unsafe fn(*mut MatcherStringViewBasicStringView),
    pub describe_to: unsafe fn(*const MatcherStringViewBasicStringView, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const MatcherStringViewBasicStringView, *mut basic_ostream),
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
            MatcherBaseStringViewBasicStringView::describe_to(p0 as *const MatcherBaseStringViewBasicStringView, p1)
        },
        describe_negation_to: |p0, p1| unsafe {
            MatcherBaseStringViewBasicStringView::describe_negation_to(
                p0 as *const MatcherBaseStringViewBasicStringView,
                p1,
            )
        },
    },
},));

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
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self)
    where
        Impl: ConstructCopy,
    {
        <Impl as ConstructCopy>::construct_copy(&raw mut (*this).impl_, &raw const (*p1).impl_);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        Impl: ConstructMove,
    {
        <Impl as ConstructMove>::construct_move(&raw mut (*this).impl_, &raw mut (*p1).impl_);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Impl: gmock_matchers::Destroy,
    {
        <Impl as gmock_matchers::Destroy>::destroy(&raw mut (*this).impl_);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, an_impl: *const Impl)
    where
        Impl: ConstructCopy,
    {
        <Impl as ConstructCopy>::construct_copy(&raw mut (*this).impl_, an_impl);
    }

    #[inline]
    pub unsafe fn new(an_impl: Impl) -> Self { Self { impl_: an_impl } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_string_matcher(ret: *mut MatcherString, this: *const Self)
    where
        PolymorphicMatcherMonomorphicImplVtable<Impl, *const basic_string<i8>>: Construct_4<Impl>,
    {
        let p = rt::operator_new(size_of::<PolymorphicMatcherMonomorphicImplVtable<Impl, *const basic_string<i8>>>())
            as *mut PolymorphicMatcherMonomorphicImplVtable<Impl, *const basic_string<i8>>;
        <PolymorphicMatcherMonomorphicImplVtable<Impl, *const basic_string<i8>> as Construct_4<Impl>>::construct(
            p,
            &raw const (*this).impl_,
        );
        MatcherString::construct(ret, p as *const MatcherInterfaceVtable<*const basic_string<i8>>);
    }
}

impl<Impl: Copy>
    json_parser::ConstructCopy<*const PolymorphicMatcher<Impl>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PolymorphicMatcher<Impl>
where
    Impl: ConstructCopy,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { PolymorphicMatcher::<Impl>::construct_copy(this, p1) }
}

impl<Impl: Copy> json_parser::ConstructCopy<*mut PolymorphicMatcher<Impl>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for PolymorphicMatcher<Impl>
where
    Impl: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { PolymorphicMatcher::<Impl>::construct_move(this, p1) }
}

impl<Impl: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for PolymorphicMatcher<Impl>
where
    Impl: gmock_matchers::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PolymorphicMatcher::<Impl>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcherMonomorphicImplVtable<Impl, T> {
    pub base: MatcherInterfaceVtable<T>,
    pub impl_: Impl,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcherMonomorphicImplVtable_2<Impl, T> {
    pub destroy: unsafe fn(*mut PolymorphicMatcherMonomorphicImplVtable<Impl, T>),
    pub delete: unsafe fn(*mut PolymorphicMatcherMonomorphicImplVtable<Impl, T>),
    pub describe_to: unsafe fn(*const PolymorphicMatcherMonomorphicImplVtable<Impl, T>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const PolymorphicMatcherMonomorphicImplVtable<Impl, T>, *mut basic_ostream),
    pub match_and_explain:
        unsafe fn(*const PolymorphicMatcherMonomorphicImplVtable<Impl, T>, T, *mut MatchResultListener) -> bool,
}

impl<Impl: Copy> rt::Destroy for PolymorphicMatcher<Impl>
where
    Impl: gmock_matchers::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut PolymorphicMatcher<Impl>) { PolymorphicMatcher::<Impl>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl ToNodePtrMatcher for PolymorphicMatcher<IsNullMatcher> {
    #[inline(always)]
    unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self) {
        PolymorphicMatcher::<IsNullMatcher>::to_node_ptr_matcher(ret, this)
    }
}

#[cfg(feature = "unittests")]
pub type MonomorphicImplStringEndsWithMatcher =
    PolymorphicMatcherMonomorphicImplVtable<EndsWithMatcher, *const basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type MonomorphicImplStringHasSubstrMatcher =
    PolymorphicMatcherMonomorphicImplVtable<HasSubstrMatcher, *const basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type MonomorphicImplMatchesRegexMatcher =
    PolymorphicMatcherMonomorphicImplVtable<MatchesRegexMatcher, *const basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type MonomorphicImplStringStartsWithMatcher =
    PolymorphicMatcherMonomorphicImplVtable<StartsWithMatcher, *const basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type PolymorphicMatcherMonomorphicImplVtableStringEndsWithMatcher =
    PolymorphicMatcherMonomorphicImplVtable_2<EndsWithMatcher, *const basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type PolymorphicMatcherMonomorphicImplVtableStringHasSubstrMatcher =
    PolymorphicMatcherMonomorphicImplVtable_2<HasSubstrMatcher, *const basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type PolymorphicMatcherMonomorphicImplVtableMatchesRegexMatcher =
    PolymorphicMatcherMonomorphicImplVtable_2<MatchesRegexMatcher, *const basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type PolymorphicMatcherMonomorphicImplVtableStringStartsWithMatcher =
    PolymorphicMatcherMonomorphicImplVtable_2<StartsWithMatcher, *const basic_string<i8>>;

pub trait Construct_4<Impl>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const Impl);
}

#[cfg(feature = "unittests")]
impl Construct_4<EndsWithMatcher> for MonomorphicImplStringEndsWithMatcher {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const EndsWithMatcher) {
        MonomorphicImplStringEndsWithMatcher::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_4<HasSubstrMatcher> for MonomorphicImplStringHasSubstrMatcher {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const HasSubstrMatcher) {
        MonomorphicImplStringHasSubstrMatcher::construct(this, impl_)
    }
}

#[cfg(feature = "unittests")]
impl Construct_4<StartsWithMatcher> for MonomorphicImplStringStartsWithMatcher {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, impl_: *const StartsWithMatcher) {
        MonomorphicImplStringStartsWithMatcher::construct(this, impl_)
    }
}

/// Creates a matcher from its implementation.
/// DEPRECATED: Especially in the generic code, prefer:
///   Matcher<T>(new MyMatcherImpl<const T&>(...));
///
/// make_matcher may create a Matcher that accepts its argument by value, which
/// leads to unnecessary copies & lack of support for non-copyable types.
#[inline]
pub unsafe fn make_matcher<T: Copy>(ret: *mut Matcher<T>, impl_: *const MatcherInterfaceVtable<T>)
where
    Matcher<T>: Construct_8<T>,
{
    <Matcher<T> as Construct_8<T>>::construct(ret, impl_);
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
    Impl: ConstructCopy,
{
    PolymorphicMatcher::<Impl>::construct(ret, impl_);
}

#[inline]
pub unsafe fn make_polymorphic_matcher_2<Impl: Copy>(impl_: Impl) -> PolymorphicMatcher<Impl> {
    PolymorphicMatcher::<Impl>::new(impl_)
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

pub type ComparisonBaseUseCounterFeature = ComparisonBase<pair<UseCounterFeature, i32>>;

impl ComparisonBase<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_move(&raw mut (*this).rhs, &raw mut (*p1).rhs);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).rhs); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, rhs: *const basic_string<i8>) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).rhs, rhs);
    }

    #[inline]
    pub unsafe fn match_and_explain_string_string(
        this: *const Self,
        lhs: *const basic_string<i8>,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_string::<basic_string<i8>>(lhs, &raw const (*this).rhs)
    }

    #[inline]
    pub unsafe fn match_and_explain_string_string_view(
        this: *const Self,
        lhs: basic_string_view<i8, CharTraitsI8>,
        p2: *mut basic_ostream,
    ) -> bool {
        rt::zeroed!(EqualToVoid).call_string_view(lhs, &raw const (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_string(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<basic_string<i8>>::desc()), c" ".as_ptr());
        universal_print_string(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_string(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<basic_string<i8>>::negated_desc()), c" ".as_ptr());
        universal_print_string(&raw const (*this).rhs, os);
    }
}

impl<Rhs: Copy> ComparisonBase<Rhs> {
    #[inline]
    pub unsafe fn new(rhs: Rhs) -> Self { Self { rhs } }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, lhs: Rhs, p2: *mut basic_ostream) -> bool
    where
        Rhs: Eq,
    {
        rt::zeroed!(EqualToVoid).call::<Rhs>(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_ostream(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".as_ptr());
        universal_print_2::<Rhs>(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_to_ostream_2(this: *const Self, os: *mut basic_ostream)
    where
        basic_ostream: ostream::Shl<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".as_ptr());
        universal_print::<Rhs>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream)
    where
        Rhs: PrintTo,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::desc()), c" ".as_ptr());
        universal_print_3::<Rhs, UniversalPrinter>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_ostream(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".as_ptr());
        universal_print_2::<Rhs>(&raw const (*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_ostream_2(this: *const Self, os: *mut basic_ostream)
    where
        basic_ostream: ostream::Shl<Rhs>,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".as_ptr());
        universal_print::<Rhs>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream)
    where
        Rhs: PrintTo,
    {
        print_str(print_str(os, EqMatcher::<Rhs>::negated_desc()), c" ".as_ptr());
        universal_print_3::<Rhs, UniversalPrinter>((*this).rhs, os);
    }
}

impl<T: Copy> ComparisonBase<*mut T> {
    #[inline]
    pub unsafe fn match_and_explain_ptr(this: *const Self, lhs: *mut T, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_ptr::<T>(lhs, (*this).rhs)
    }

    #[inline]
    pub unsafe fn describe_to_ostream_3(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<*mut T>::desc()), c" ".as_ptr());
        universal_print_ptr::<*mut T, T>((*this).rhs, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to_ostream_3(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(os, EqMatcher::<*mut T>::negated_desc()), c" ".as_ptr());
        universal_print_ptr::<*mut T, T>((*this).rhs, os);
    }
}

impl<T: Copy> ComparisonBase<TNode<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn match_and_explain_node(this: *const Self, lhs: *mut Node, p2: *mut basic_ostream) -> bool {
        rt::zeroed!(EqualToVoid).call_node_t_node::<T>(lhs, (*this).rhs)
    }
}

pub trait MatchAndExplain<Lhs>: Sized {
    unsafe fn match_and_explain(this: *const Self, lhs: Lhs, p2: *mut basic_ostream) -> bool;
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<EmbedderStackState> for ComparisonBase<EmbedderStackState> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: EmbedderStackState, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<EmbedderStackState>::match_and_explain_embedder_stack_state(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<f64> for ComparisonBase<f64> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: f64, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<f64>::match_and_explain_f64(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<f32> for ComparisonBase<f32> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: f32, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<f32>::match_and_explain_f32(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<i32> for ComparisonBase<i32> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: i32, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<i32>::match_and_explain_i32(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<isize> for ComparisonBase<isize> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: isize, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<isize>::match_and_explain_isize(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<pair<UseCounterFeature, i32>> for ComparisonBaseUseCounterFeature {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: pair<UseCounterFeature, i32>, p2: *mut basic_ostream) -> bool {
        ComparisonBaseUseCounterFeature::match_and_explain_use_counter_feature(this, lhs, p2)
    }
}

impl MatchAndExplain<basic_string_view<i8, CharTraitsI8>> for ComparisonBase<basic_string<i8>> {
    #[inline(always)]
    unsafe fn match_and_explain(
        this: *const Self,
        lhs: basic_string_view<i8, CharTraitsI8>,
        p2: *mut basic_ostream,
    ) -> bool {
        ComparisonBase::<basic_string<i8>>::match_and_explain_string_string_view(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<u8> for ComparisonBase<u8> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: u8, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<u8>::match_and_explain_u8(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<u32> for ComparisonBase<u32> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: u32, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<u32>::match_and_explain_u32_u32(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<usize> for ComparisonBase<u32> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: usize, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<u32>::match_and_explain_u32_usize(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<usize> for ComparisonBase<usize> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: usize, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<usize>::match_and_explain_usize(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<u16> for ComparisonBase<u16> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: u16, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<u16>::match_and_explain_u16(this, lhs, p2)
    }
}

impl<T: Copy> MatchAndExplain<*mut T> for ComparisonBase<*mut T> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: *mut T, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<*mut T>::match_and_explain_ptr(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<Handle<HeapObject>> for ComparisonBase<Handle<HeapObject>> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: Handle<HeapObject>, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<Handle<HeapObject>>::match_and_explain_heap_object(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<MachineRepresentation> for ComparisonBase<MachineRepresentation> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: MachineRepresentation, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<MachineRepresentation>::match_and_explain_machine_representation(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<MachineType> for ComparisonBase<MachineType> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: MachineType, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<MachineType>::match_and_explain_machine_type(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> MatchAndExplain<*mut Node> for ComparisonBase<TNode<T>> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: *mut Node, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<TNode<T>>::match_and_explain_node(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<TryAbortResult> for ComparisonBase<TryAbortResult> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: TryAbortResult, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<TryAbortResult>::match_and_explain_try_abort_result(this, lhs, p2)
    }
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<NumberOperationHint> for ComparisonBase<NumberOperationHint> {
    #[inline(always)]
    unsafe fn match_and_explain(this: *const Self, lhs: NumberOperationHint, p2: *mut basic_ostream) -> bool {
        ComparisonBase::<NumberOperationHint>::match_and_explain_number_operation_hint(this, lhs, p2)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqMatcher<Rhs> {
    pub base: ComparisonBase<Rhs>,
}

pub type EqMatcherUseCounterFeature = EqMatcher<pair<UseCounterFeature, i32>>;

impl EqMatcher<basic_string<i8>> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ComparisonBase::<basic_string<i8>>::construct_move(
            this as *mut ComparisonBase<basic_string<i8>>,
            p1 as *mut ComparisonBase<basic_string<i8>>,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ComparisonBase::<basic_string<i8>>::destroy(this as *mut ComparisonBase<basic_string<i8>>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, rhs: *const basic_string<i8>) {
        ComparisonBase::<basic_string<i8>>::construct(this as *mut ComparisonBase<basic_string<i8>>, rhs);
    }
}

impl json_parser::ConstructCopy<*mut EqMatcher<basic_string<i8>>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for EqMatcher<basic_string<i8>>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { EqMatcher::<basic_string<i8>>::construct_move(this, p1) }
}

impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for EqMatcher<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EqMatcher::<basic_string<i8>>::destroy(this) }
}

impl<Rhs: Copy> EqMatcher<Rhs> {
    #[inline]
    pub unsafe fn new(rhs: Rhs) -> Self { Self { base: ComparisonBase::<Rhs>::new(rhs) } }

    #[inline]
    pub unsafe fn desc() -> *const i8 { c"is equal to".as_ptr() }

    #[inline]
    pub unsafe fn negated_desc() -> *const i8 { c"isn't equal to".as_ptr() }
}

impl rt::Destroy for EqMatcher<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqMatcher<basic_string<i8>>) { EqMatcher::<basic_string<i8>>::destroy(this) }
}

pub trait New<Rhs>: Sized {
    unsafe fn new(rhs: *const Rhs) -> Self;
}

#[cfg(feature = "unittests")]
impl New<*mut rt::c_void> for EqMatcher<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn new(rhs: *const *mut rt::c_void) -> Self { EqMatcher::<*mut rt::c_void>::from_mutrtcvoid(rhs) }
}

#[cfg(feature = "unittests")]
impl New<FieldAccess> for EqMatcher<FieldAccess> {
    #[inline(always)]
    unsafe fn new(rhs: *const FieldAccess) -> Self { EqMatcher::<FieldAccess>::from_field_access(rhs) }
}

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
    pub unsafe fn new_copy(p1: *const Self) -> Self {
        Self { regex: shared_ptr::<RE, *const RE>::new_copy((*p1).regex), full_match: (*p1).full_match }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { shared_ptr::<RE, *const RE>::destroy(&raw mut (*this).regex); }
}

#[cfg(feature = "unittests")]
impl gmock_matchers::Destroy for MatchesRegexMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MatchesRegexMatcher::destroy(this) }
}

#[cfg(feature = "unittests")]
impl MatchesRegexMatcher {
    #[inline]
    pub unsafe fn new(regex: *const RE, full_match: bool) -> Self {
        Self {
            regex: shared_ptr::<RE, *const RE>::with_p::<
                ConstUniquePtr<RE>,
                RE,
                shared_ptr_shared_ptr_default_delete<RE, RE>,
            >(regex),
            full_match,
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(
            print_str(os, if (*this).full_match { c"matches".as_ptr() } else { c"contains".as_ptr() }),
            c" regular expression ".as_ptr(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), RE::pattern((*this).regex.arrow()), rt::zeroed!(allocator<i8>));
            UniversalPrinter::print_string(t.live(), os);
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(
            print_str(
                print_str(os, c"doesn't ".as_ptr()),
                if (*this).full_match { c"match".as_ptr() } else { c"contain".as_ptr() },
            ),
            c" regular expression ".as_ptr(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), RE::pattern((*this).regex.arrow()), rt::zeroed!(allocator<i8>));
            UniversalPrinter::print_string(t.live(), os);
        }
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

/// Creates a polymorphic matcher that matches anything equal to x.
/// Note: if the parameter of Eq() were declared as const T&, Eq("foo")
/// wouldn't compile.
#[inline]
pub unsafe fn eq<T: Copy>(x: T) -> EqMatcher<T> { EqMatcher::<T>::new(x) }

#[inline]
pub unsafe fn eq_2<T: Copy>(x: T) -> EqMatcher<T>
where
    EqMatcher<T>: New<T>,
{
    <EqMatcher<T> as New<T>>::new(&raw const x)
}

#[inline]
pub unsafe fn eq_string(ret: *mut EqMatcher<basic_string<i8>>, x: *mut basic_string<i8>) {
    EqMatcher::<basic_string<i8>>::construct(ret, x);
}

pub trait Construct_2<T>: Sized {
    unsafe fn construct(this: *mut Self, value: T);
}

#[cfg(feature = "unittests")]
impl Construct_2<EmbedderStackState> for Matcher<*const EmbedderStackState, EmbedderStackState> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: EmbedderStackState) {
        Matcher::<*const EmbedderStackState, EmbedderStackState>::construct_from_value(this, value)
    }
}

#[cfg(feature = "unittests")]
impl Construct_2<f64> for Matcher<*const f64, f64> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: f64) { Matcher::<*const f64, f64>::construct_from_value(this, value) }
}

#[cfg(feature = "unittests")]
impl Construct_2<i32> for Matcher<*const i32, i32> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: i32) { Matcher::<*const i32, i32>::construct_from_value(this, value) }
}

#[cfg(feature = "unittests")]
impl Construct_2<pair<UseCounterFeature, i32>> for MatcherUseCounterFeature {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: pair<UseCounterFeature, i32>) {
        MatcherUseCounterFeature::construct_from_value(this, value)
    }
}

#[cfg(feature = "unittests")]
impl Construct_2<u8> for Matcher<*const u8, u8> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: u8) { Matcher::<*const u8, u8>::construct_from_value(this, value) }
}

#[cfg(feature = "unittests")]
impl Construct_2<u16> for Matcher<*const u16, u16> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: u16) { Matcher::<*const u16, u16>::construct_from_value(this, value) }
}

#[cfg(feature = "unittests")]
impl Construct_2<*mut BasicBlock> for Matcher<*const *mut BasicBlock, *mut BasicBlock> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut BasicBlock) {
        Matcher::<*const *mut BasicBlock, *mut BasicBlock>::construct_from_value(this, value)
    }
}

#[cfg(feature = "unittests")]
impl Construct_2<*mut Node> for Matcher<*const *mut Node, *mut Node> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut Node) {
        Matcher::<*const *mut Node, *mut Node>::construct_from_value(this, value)
    }
}
