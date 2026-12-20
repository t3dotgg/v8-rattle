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

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, atomic_i32};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_relaxed};
use crate::lib::__functional::operations::__Cr_equal_to_ba65a;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_b9cf3, unique_ptr_IdleTask};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{vector_JsType, vector_i32, vector_string, vector_u16};
use crate::lib::map::map_u32_i32;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_Node_ptr_Node_ptr};
use crate::lib::unordered_set::unordered_set_string;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT, Word32T};
use crate::src::compiler::common_operator::IfValueParameters;
use crate::src::compiler::js_operator::ContextAccess;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{StackSlotRepresentation, StoreRepresentation};
use crate::src::compiler::node::{Node, Node_Inputs, Node_Uses};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::compiler::simplified_operator::{ElementAccess, FieldAccess, ObjectAccess};
use crate::src::handles::handles::Handle;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::{BitMask_u32_16, BitMask_usize_8_3};
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::common::copies::lib::tuple::{
    get_0_5466, get_0_5d6f, get_0_7900, get_0_f89d, make_tuple_36b8, make_tuple_4bc2, make_tuple_c96f, make_tuple_fecf,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::AnythingMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, op_shl};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrint_string, internal_UniversalPrint_T_ostream_ptr_1190_3fe17,
    internal_UniversalPrint_T_ostream_ptr_1190_6190b, internal_UniversalPrint_T_ostream_ptr_1190_793d5,
    internal_UniversalPrinter_13655,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{GTEST_FATAL, GTestLog, RE};
use crate::third_party::googletest::src::googletest::src::gtest::IsTrue;
use crate::third_party::inspector_protocol::crdtp::status::Status;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_u32, tuple_Node_ptr_458a,
    tuple_unique_ptr_Task_e724,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MakePolymorphicMatcher_MatchesRegexMatcher;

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
pub struct MatchResultListener_vtable {
    pub destroy: unsafe fn(*mut MatchResultListener),
    pub delete: unsafe fn(*mut MatchResultListener),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchResultListener {
    pub vptr: *const rt::Table,
    pub stream_: *mut ostream,
}

pub static MatchResultListener_VTABLE: rt::Const<(rt::VTable<MatchResultListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatchResultListener_vtable {
            destroy: MatchResultListener::dtor,
            delete: |p0| unsafe {
                MatchResultListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl MatchResultListener {
    /// Creates a listener object with the given underlying ostream.  The
    /// listener does not own the ostream, and does not dereference it
    /// in the constructor or destructor.
    #[inline]
    pub unsafe fn new(os: *mut ostream) -> Self {
        Self { vptr: &raw const MatchResultListener_VTABLE.0.0.slots as *const rt::Table, stream_: os }
    }

    /// Streams x to the underlying ostream; does nothing if the ostream
    /// is NULL.
    #[inline]
    pub unsafe fn op_shl<const N: usize>(this: *mut Self, x: *const [i8; N]) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, x as *const i8);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_const_i8_ptr(this: *mut Self, x: *const *const i8) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_char_traits_i8_i8_ptr((*this).stream_, *x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_string(this: *mut Self, x: *const string) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl_i8_char_traits_i8_allocator_i8((*this).stream_, x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_Message(this: *mut Self, x: *const Message) -> *mut Self {
        if !(*this).stream_.is_null() {
            op_shl((*this).stream_, x);
        }
        this
    }

    #[inline]
    pub unsafe fn op_shl_usize(this: *mut Self, x: *const usize) -> *mut Self {
        if !(*this).stream_.is_null() {
            ostream::op_shl_usize((*this).stream_, *x);
        }
        this
    }

    /// Returns the underlying ostream.
    #[inline]
    pub unsafe fn stream(this: *mut Self) -> *mut ostream { (*this).stream_ }

    /// Returns true if and only if the listener is interested in an explanation
    /// of the match result.  A matcher's MatchAndExplain() method can use
    /// this information to avoid generating the explanation when no one
    /// intends to hear it.
    #[inline]
    pub unsafe fn IsInterested(this: *const Self) -> bool { !(*this).stream_.is_null() }

    /// Makes this class abstract.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

/// An instance of a subclass of this knows how to describe itself as a
/// matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherDescriberInterface_vtable {
    pub destroy: unsafe fn(*mut MatcherDescriberInterface),
    pub delete: unsafe fn(*mut MatcherDescriberInterface),
    pub DescribeTo: unsafe fn(*const MatcherDescriberInterface, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const MatcherDescriberInterface, *mut ostream),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherDescriberInterface {
    pub vptr: *const rt::Table,
}

pub static MatcherDescriberInterface_VTABLE: rt::Const<(rt::VTable<MatcherDescriberInterface_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherDescriberInterface_vtable {
            destroy: MatcherDescriberInterface::dtor,
            delete: |p0| unsafe {
                MatcherDescriberInterface::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| rt::pure_virtual(),
            DescribeNegationTo: MatcherDescriberInterface::DescribeNegationTo,
        },
    },));

impl MatcherDescriberInterface {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const MatcherDescriberInterface_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// Describes the negation of this matcher to an ostream.  For
    /// example, if the description of this matcher is "is greater than
    /// 7", the negated description could be "is not greater than 7".
    /// You are not required to override this when implementing
    /// MatcherInterface, but it is highly advised so that your matcher
    /// can produce good error messages.
    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"not (".as_ptr());
        ((**(this as *const *const MatcherDescriberInterface_vtable)).DescribeTo)(this, os);
        op_shl_char_traits_i8_i8_ptr(os, c")".as_ptr());
    }
}

/// The implementation of a matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherInterface<T> {
    pub base: MatcherDescriberInterface,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherInterface_vtable<T> {
    pub destroy: unsafe fn(*mut MatcherInterface<T>),
    pub delete: unsafe fn(*mut MatcherInterface<T>),
    pub DescribeTo: unsafe fn(*const MatcherInterface<T>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const MatcherInterface<T>, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const MatcherInterface<T>, T, *mut MatchResultListener) -> bool,
}

pub type MatcherInterface_span_const_i32_ref = MatcherInterface<*const __Cr_span_af3c9<i32, *const i32>>;

pub type MatcherInterface_span_const_i32_ref_vtable = MatcherInterface_vtable<*const __Cr_span_af3c9<i32, *const i32>>;

pub type MatcherInterface_span_i32_ref = MatcherInterface<*const __Cr_span_af3c9<i32, *mut i32>>;

pub type MatcherInterface_span_i32_ref_vtable = MatcherInterface_vtable<*const __Cr_span_af3c9<i32, *mut i32>>;

/// A match result listener that ignores the explanation.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyMatchResultListener {
    pub base: MatchResultListener,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyMatchResultListener_vtable {
    pub destroy: unsafe fn(*mut DummyMatchResultListener),
    pub delete: unsafe fn(*mut DummyMatchResultListener),
}

impl rt::Destroy for DummyMatchResultListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut DummyMatchResultListener) { DummyMatchResultListener::dtor(this) }
}

pub static DummyMatchResultListener_VTABLE: rt::Const<(rt::VTable<DummyMatchResultListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DummyMatchResultListener_vtable {
            destroy: DummyMatchResultListener::dtor,
            delete: |p0| unsafe {
                DummyMatchResultListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl DummyMatchResultListener {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MatchResultListener::dtor(this as *mut MatchResultListener); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: MatchResultListener::new(std::ptr::null_mut::<ostream>()) };
        this.base.vptr = &raw const DummyMatchResultListener_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPayloadBase {
    pub ref_: atomic_i32,
}

impl SharedPayloadBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { ref_: atomic_i32::__Cr_new_T_c444d(1) } }

    #[inline]
    pub unsafe fn Ref(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<i32>::fetch_add(&raw mut (*this).ref_.base, 1, memory_order_relaxed);
    }

    #[inline]
    pub unsafe fn Unref(this: *mut Self) -> bool {
        __Cr___atomic_base_b8bb1::<i32>::fetch_sub(&raw mut (*this).ref_.base, 1, memory_order_acq_rel) == 1
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedPayload<T> {
    pub base: SharedPayloadBase,
    pub value: T,
}

pub type SharedPayload_1eda = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const *mut i8>>>;

impl<T: Copy> SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_dtor_cdca3(this: *mut Self) {
        __Cr_unique_ptr_b9cf3::<MatcherInterface<T>>::__Cr_dtor_20db7(&raw mut (*this).value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(v: *mut __Cr_unique_ptr_b9cf3<MatcherInterface<T>>) -> Self {
        Self { base: SharedPayloadBase::new(), value: __Cr_unique_ptr_b9cf3::<MatcherInterface<T>>::new(v) }
    }
}

pub type SharedPayload_5138 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const GCConfig>>>;

pub type SharedPayload_3406 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const f64>>>;

pub type SharedPayload_afc0 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const f32>>>;

pub type SharedPayload_3718 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const i32>>>;

pub type SharedPayload_044f = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const map_u32_i32>>>;

pub type SharedPayload_140d = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const string>>>;

pub type SharedPayload_551a = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const __Cr_unique_ptr_Task_abff1>>>;

pub type SharedPayload_d78c = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const unordered_set_string>>>;

pub type SharedPayload_0b6d = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const vector_i32>>>;

pub type SharedPayload_668e = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const vector_string>>>;

pub type SharedPayload_2378 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const vector_JsType>>>;

pub type SharedPayload_00cb = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const vector_u16>>>;

pub type SharedPayload_61e5 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const BasicBlock>>>;

pub type SharedPayload_60af = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const Node_Inputs>>>;

pub type SharedPayload_8aaf = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const Node_Uses>>>;

pub type SharedPayload_bd61 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const BitMask_u32_16>>>;

pub type SharedPayload_1889 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const BitMask_usize_8_3>>>;

pub type SharedPayload_c27c = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const Status>>>;

pub type SharedPayload_32e9 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<f64>>>;

pub type SharedPayload_c22c = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*mut Node>>>;

pub type SharedPayload_c653 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<*const *mut Node>>>;

pub type SharedPayload_2252 = SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<Status>>>;

impl SharedPayload<EqMatcher<string>> {
    #[inline]
    pub unsafe fn internal_dtor_73234(this: *mut Self) { EqMatcher::<string>::dtor(&raw mut (*this).value); }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_ref_1f939(this: *mut Self, v: *mut EqMatcher<string>) {
        *(this as *mut SharedPayloadBase) = SharedPayloadBase::new();
        EqMatcher::<string>::internal_ctor_EqMatcher_string_ref_610a6(&raw mut (*this).value, v);
    }

    #[inline]
    pub unsafe fn internal_Destroy_SharedPayloadBase_ptr_5401b(shared: *mut SharedPayloadBase) {
        if !(shared as *mut Self).is_null() {
            Self::internal_dtor_73234(shared as *mut Self);
            rt::operator_delete(shared as *mut rt::c_void);
        }
    }
}

/// An internal class for implementing Matcher<T>, which will derive
/// from it.  We put functionalities common to all Matcher<T>
/// specializations here to avoid code duplication.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase<T, U> {
    pub base: MatcherDescriberInterface,
    pub vtable_: *const MatcherBase_VTable<T, U>,
    pub buffer_: MatcherBase_Buffer<T>,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_vtable<T, U> {
    pub destroy: unsafe fn(*mut MatcherBase<T, U>),
    pub delete: unsafe fn(*mut MatcherBase<T, U>),
    pub DescribeTo: unsafe fn(*const MatcherBase<T, U>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const MatcherBase<T, U>, *mut ostream),
    pub _of: std::marker::PhantomData<T>,
}

pub type MatcherBase_dd2b = MatcherBase<*const pair<u32, i32>, pair<u32, i32>>;

pub type MatcherBase_dd2b_vtable = MatcherBase_vtable<*const pair<u32, i32>, pair<u32, i32>>;

pub type MatcherBase_span_const_i32_ref =
    MatcherBase<*const __Cr_span_af3c9<i32, *const i32>, __Cr_span_af3c9<i32, *const i32>>;

pub type MatcherBase_span_const_i32_ref_vtable =
    MatcherBase_vtable<*const __Cr_span_af3c9<i32, *const i32>, __Cr_span_af3c9<i32, *const i32>>;

pub type MatcherBase_span_i32_ref = MatcherBase<*const __Cr_span_af3c9<i32, *mut i32>, __Cr_span_af3c9<i32, *mut i32>>;

pub type MatcherBase_span_i32_ref_vtable =
    MatcherBase_vtable<*const __Cr_span_af3c9<i32, *mut i32>, __Cr_span_af3c9<i32, *mut i32>>;

pub static MatcherBase_string_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<*const string, string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<*const string, string> {
            destroy: MatcherBase::<*const string, string>::internal_dtor_8e82e,
            delete: |p0| unsafe {
                MatcherBase::<*const string, string>::internal_dtor_8e82e(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<*const string, string>::internal_DescribeTo_ostream_ptr_const_16874,
            DescribeNegationTo:
                MatcherBase::<*const string, string>::internal_DescribeNegationTo_ostream_ptr_const_62e5b,
            _of: std::marker::PhantomData,
        },
    },));

pub type MatcherBase_string_view_ref =
    MatcherBase<*const basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

pub type MatcherBase_string_view_ref_vtable =
    MatcherBase_vtable<*const basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

pub static MatcherBase_string_view_ref_VTABLE: rt::Const<(rt::VTable<MatcherBase_string_view_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_string_view_ref_vtable {
            destroy: MatcherBase_string_view_ref::internal_dtor_27d38,
            delete: |p0| unsafe {
                MatcherBase_string_view_ref::internal_dtor_27d38(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_string_view_ref::internal_DescribeTo_ostream_ptr_const_969e9,
            DescribeNegationTo: MatcherBase_string_view_ref::internal_DescribeNegationTo_ostream_ptr_const_42d8a,
            _of: std::marker::PhantomData,
        },
    },));

pub type MatcherBase_tuple_EmbedderStackState_ref = MatcherBase<*const __Cr_tuple_39ed7<i32>, __Cr_tuple_39ed7<i32>>;

pub type MatcherBase_tuple_EmbedderStackState_ref_vtable =
    MatcherBase_vtable<*const __Cr_tuple_39ed7<i32>, __Cr_tuple_39ed7<i32>>;

pub type MatcherBase_tuple_GCConfig_ref = MatcherBase<*const __Cr_tuple_39ed7<GCConfig>, __Cr_tuple_39ed7<GCConfig>>;

pub type MatcherBase_tuple_GCConfig_ref_vtable =
    MatcherBase_vtable<*const __Cr_tuple_39ed7<GCConfig>, __Cr_tuple_39ed7<GCConfig>>;

pub type MatcherBase_tuple_f64_ref = MatcherBase<*const __Cr_tuple_39ed7<f64>, __Cr_tuple_39ed7<f64>>;

pub type MatcherBase_tuple_f64_ref_vtable = MatcherBase_vtable<*const __Cr_tuple_39ed7<f64>, __Cr_tuple_39ed7<f64>>;

pub type MatcherBase_tuple_usize_ref = MatcherBase<*const __Cr_tuple_39ed7<usize>, __Cr_tuple_39ed7<usize>>;

pub type MatcherBase_tuple_usize_ref_vtable =
    MatcherBase_vtable<*const __Cr_tuple_39ed7<usize>, __Cr_tuple_39ed7<usize>>;

pub type MatcherBase_tuple_Isolate_ptr_ref =
    MatcherBase<*const __Cr_tuple_39ed7<*mut Isolate>, __Cr_tuple_39ed7<*mut Isolate>>;

pub type MatcherBase_tuple_Isolate_ptr_ref_vtable =
    MatcherBase_vtable<*const __Cr_tuple_39ed7<*mut Isolate>, __Cr_tuple_39ed7<*mut Isolate>>;

pub type MatcherBase_tuple_Node_ptr_ref = MatcherBase<*const __Cr_tuple_39ed7<*mut Node>, __Cr_tuple_39ed7<*mut Node>>;

pub type MatcherBase_tuple_Node_ptr_ref_vtable =
    MatcherBase_vtable<*const __Cr_tuple_39ed7<*mut Node>, __Cr_tuple_39ed7<*mut Node>>;

pub type MatcherBase_u32_array_ref = MatcherBase<*const [u32; 4], [u32; 4]>;

pub type MatcherBase_u32_array_ref_vtable = MatcherBase_vtable<*const [u32; 4], [u32; 4]>;

pub type MatcherBase_Local_Value_ref = MatcherBase<*const Local<Value>, Local<Value>>;

pub type MatcherBase_Local_Value_ref_vtable = MatcherBase_vtable<*const Local<Value>, Local<Value>>;

pub type MatcherBase_Vector_const_i32_ref = MatcherBase<*const base_Vector_d161b<i32>, base_Vector_d161b<i32>>;

pub type MatcherBase_Vector_const_i32_ref_vtable =
    MatcherBase_vtable<*const base_Vector_d161b<i32>, base_Vector_d161b<i32>>;

pub type MatcherBase_Vector_i32_ref = MatcherBase<*const base_Vector_02473<i32>, base_Vector_02473<i32>>;

pub type MatcherBase_Vector_i32_ref_vtable = MatcherBase_vtable<*const base_Vector_02473<i32>, base_Vector_02473<i32>>;

pub type MatcherBase_TNode_Context_ref = MatcherBase<*const TNode<Context>, TNode<Context>>;

pub type MatcherBase_TNode_Context_ref_vtable = MatcherBase_vtable<*const TNode<Context>, TNode<Context>>;

pub type MatcherBase_TNode_Int32T_ref = MatcherBase<*const TNode<Int32T>, TNode<Int32T>>;

pub type MatcherBase_TNode_Int32T_ref_vtable = MatcherBase_vtable<*const TNode<Int32T>, TNode<Int32T>>;

pub type MatcherBase_TNode_IntPtrT_ref = MatcherBase<*const TNode<IntPtrT>, TNode<IntPtrT>>;

pub type MatcherBase_TNode_IntPtrT_ref_vtable = MatcherBase_vtable<*const TNode<IntPtrT>, TNode<IntPtrT>>;

pub type MatcherBase_TNode_Object_ref = MatcherBase<*const TNode<Object>, TNode<Object>>;

pub type MatcherBase_TNode_Object_ref_vtable = MatcherBase_vtable<*const TNode<Object>, TNode<Object>>;

pub type MatcherBase_TNode_Smi_ref = MatcherBase<*const TNode<Smi>, TNode<Smi>>;

pub type MatcherBase_TNode_Smi_ref_vtable = MatcherBase_vtable<*const TNode<Smi>, TNode<Smi>>;

pub type MatcherBase_TNode_Uint32T_ref = MatcherBase<*const TNode<Uint32T>, TNode<Uint32T>>;

pub type MatcherBase_TNode_Uint32T_ref_vtable = MatcherBase_vtable<*const TNode<Uint32T>, TNode<Uint32T>>;

pub type MatcherBase_TNode_UintPtrT_ref = MatcherBase<*const TNode<UintPtrT>, TNode<UintPtrT>>;

pub type MatcherBase_TNode_UintPtrT_ref_vtable = MatcherBase_vtable<*const TNode<UintPtrT>, TNode<UintPtrT>>;

pub type MatcherBase_ZoneVector_BasicBlock_ptr_ref =
    MatcherBase<*const ZoneVector<*mut BasicBlock>, ZoneVector<*mut BasicBlock>>;

pub type MatcherBase_ZoneVector_BasicBlock_ptr_ref_vtable =
    MatcherBase_vtable<*const ZoneVector<*mut BasicBlock>, ZoneVector<*mut BasicBlock>>;

pub type MatcherBase_ZoneVector_Node_ptr_ref = MatcherBase<*const ZoneVector<*mut Node>, ZoneVector<*mut Node>>;

pub type MatcherBase_ZoneVector_Node_ptr_ref_vtable =
    MatcherBase_vtable<*const ZoneVector<*mut Node>, ZoneVector<*mut Node>>;

pub static MatcherBase_string_VTABLE: rt::Const<(rt::VTable<MatcherBase_vtable<string, string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_vtable::<string, string> {
            destroy: MatcherBase::<string, string>::internal_dtor_ce832,
            delete: |p0| unsafe {
                MatcherBase::<string, string>::internal_dtor_ce832(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase::<string, string>::internal_DescribeTo_ostream_ptr_const_335a0,
            DescribeNegationTo: MatcherBase::<string, string>::internal_DescribeNegationTo_ostream_ptr_const_07895,
            _of: std::marker::PhantomData,
        },
    },));

pub type MatcherBase_string_view =
    MatcherBase<basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

pub type MatcherBase_string_view_vtable =
    MatcherBase_vtable<basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

pub static MatcherBase_string_view_VTABLE: rt::Const<(rt::VTable<MatcherBase_string_view_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherBase_string_view_vtable {
            destroy: MatcherBase_string_view::internal_dtor_1a56d,
            delete: |p0| unsafe {
                MatcherBase_string_view::internal_dtor_1a56d(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: MatcherBase_string_view::internal_DescribeTo_ostream_ptr_const_d6a06,
            DescribeNegationTo: MatcherBase_string_view::internal_DescribeNegationTo_ostream_ptr_const_3de33,
            _of: std::marker::PhantomData,
        },
    },));

pub type MatcherBase_Local_Object =
    MatcherBase<Local<crate::include::v8_object::Object>, Local<crate::include::v8_object::Object>>;

pub type MatcherBase_Local_Object_vtable =
    MatcherBase_vtable<Local<crate::include::v8_object::Object>, Local<crate::include::v8_object::Object>>;

pub type MatcherBase_Local_SharedArrayBuffer = MatcherBase<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>>;

pub type MatcherBase_Local_SharedArrayBuffer_vtable =
    MatcherBase_vtable<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>>;

pub type MatcherBase_FunctionRef_fn =
    MatcherBase<FunctionRef<unsafe fn(usize) -> bool>, FunctionRef<unsafe fn(usize) -> bool>>;

pub type MatcherBase_FunctionRef_fn_vtable =
    MatcherBase_vtable<FunctionRef<unsafe fn(usize) -> bool>, FunctionRef<unsafe fn(usize) -> bool>>;

pub type MatcherBase_Handle_HeapObject = MatcherBase<Handle<HeapObject>, Handle<HeapObject>>;

pub type MatcherBase_Handle_HeapObject_vtable = MatcherBase_vtable<Handle<HeapObject>, Handle<HeapObject>>;

impl<T: Copy, U: Copy> MatcherBase<T, U> {
    /// Returns true if and only if the matcher matches x; also explains the
    /// match result to 'listener'.
    #[inline]
    pub unsafe fn MatchAndExplain(this: *const Self, x: *const U, listener: *mut MatchResultListener) -> bool {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    228,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).match_and_explain)(this, x, listener)
    }

    /// Returns true if and only if this matcher matches x.
    #[inline]
    pub unsafe fn Matches(this: *const Self, x: *const U) -> bool {
        let mut dummy = DummyMatchResultListener::new();
        let _dummy = rt::guard(&raw mut dummy);
        Self::MatchAndExplain(this, x, &raw mut dummy as *mut MatchResultListener)
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Destroy(this);
        (*this).vtable_ = (*other).vtable_;
        (*this).buffer_ = (*other).buffer_;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<T, U>>();
        this
    }

    #[inline]
    pub unsafe fn IsShared(this: *const Self) -> bool {
        !(*this).vtable_.is_null() && !(*(*this).vtable_).shared_destroy.is_none()
    }

    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::IsShared(this) && SharedPayloadBase::Unref(*(*this).buffer_.shared()) {
            rt::known((*(*this).vtable_).shared_destroy)(*(*this).buffer_.shared());
        }
    }
}

impl MatcherBase<*const string, string> {
    /// Describes this matcher to an ostream.
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_16874(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    /// Describes the negation of this matcher to an ostream.
    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_62e5b(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_ed8ac() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<*const string, string>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<*const string>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_void_EqMatcher_string_ref_276_6c44d(
        this: *mut Self,
        m: *mut EqMatcher<string>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<*const string, string>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<*const string>);
        // NOLINT
        Self::internal_Init_EqMatcher_string_EqMatcher_string_ref_439_eea9b(this, m);
    }

    #[inline]
    pub unsafe fn internal_new_MatcherBase_string_ref_ref_fccf0(other: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: (*other).vtable_,
            buffer_: (*other).buffer_,
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        (*other).vtable_ = std::ptr::null::<MatcherBase_VTable<*const string, string>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_8e82e(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_string_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    /// If the implementation uses a listener, call that.
    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_ref_ref(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<string>::internal_MatchAndExplain_string_string_ref_ostream_ptr_const_698_afd8c(
            MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Get::<string>(m) as *const ComparisonBase<string>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<string>::internal_DescribeNegationTo_ostream_ptr_const_14870(
                MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Get::<string>(m)
                    as *const ComparisonBase<string>,
                os,
            );
        } else {
            ComparisonBase::<string>::internal_DescribeTo_ostream_ptr_const_de7a7(
                MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Get::<string>(m)
                    as *const ComparisonBase<string>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_7900(&mut make_tuple_4bc2(m, MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Get::<string>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_string_0_367_5829b(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<*const string, string> {
        MatcherBase_string_ref_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_string_EqMatcher_string_ref_439_eea9b(
        this: *mut Self,
        m: *mut EqMatcher<string>,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_string_0_367_5829b(this);
        MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0::Init::<string>(this, m);
    }
}

impl MatcherBase_string_view_ref {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_969e9(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_42d8a(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_24069() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_string_view_ref_VTable>(),
            buffer_: rt::zeroed!(MatcherBase_string_view_ref_Buffer),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_void_EqMatcher_string_ref_276_c3287(
        this: *mut Self,
        m: *mut EqMatcher<string>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_string_view_ref_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_string_view_ref_Buffer);
        // NOLINT
        Self::internal_Init_EqMatcher_string_EqMatcher_string_ref_439_db947(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_27d38(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_plain_MatcherBase_string_view_ref_ref(
        p0: *const Self,
        p1: *const basic_string_view<i8, char_traits_i8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_string_view_ref(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_view_ref_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<string>::internal_DescribeNegationTo_ostream_ptr_const_14870(
                MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0::Get::<basic_string_view<i8, char_traits_i8>>(
                    m,
                ) as *const ComparisonBase<string>,
                os,
            );
        } else {
            ComparisonBase::<string>::internal_DescribeTo_ostream_ptr_const_de7a7(
                MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0::Get::<basic_string_view<i8, char_traits_i8>>(
                    m,
                ) as *const ComparisonBase<string>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_view_ref_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_f89d(&mut make_tuple_fecf(
            m,
            MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0::Get::<basic_string_view<i8, char_traits_i8>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_string_0_367_7eb0d(
        this: *mut Self,
    ) -> *const MatcherBase_string_view_ref_VTable {
        MatcherBase_string_view_ref_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_string_EqMatcher_string_ref_439_db947(
        this: *mut Self,
        m: *mut EqMatcher<string>,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_string_0_367_7eb0d(this);
        MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0::Init::<basic_string_view<i8, char_traits_i8>>(
            this, m,
        );
    }
}

impl MatcherBase<string, string> {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_335a0(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_07895(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_1e32f() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_VTable<string, string>>(),
            buffer_: rt::zeroed!(MatcherBase_Buffer<string>),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_string_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_void_EqMatcher_string_ref_276_dc088(
        this: *mut Self,
        m: *mut EqMatcher<string>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_VTable<string, string>>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_Buffer<string>);
        // NOLINT
        Self::internal_Init_EqMatcher_string_EqMatcher_string_ref_439_2842e(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_ce832(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_string_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    #[inline]
    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0(
        m: *const Self,
        value: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<string>::internal_MatchAndExplain_string_string_ref_ostream_ptr_const_698_afd8c(
            MatcherBase_string_ValuePolicy_EqMatcher_string_0::Get::<string>(m) as *const ComparisonBase<string>,
            value,
            MatchResultListener::stream(listener),
        )
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_string_0(m: *const Self, os: *mut ostream, negation: bool) {
        if negation {
            ComparisonBase::<string>::internal_DescribeNegationTo_ostream_ptr_const_14870(
                MatcherBase_string_ValuePolicy_EqMatcher_string_0::Get::<string>(m) as *const ComparisonBase<string>,
                os,
            );
        } else {
            ComparisonBase::<string>::internal_DescribeTo_ostream_ptr_const_de7a7(
                MatcherBase_string_ValuePolicy_EqMatcher_string_0::Get::<string>(m) as *const ComparisonBase<string>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_string_0(m: *const Self) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_5466(&mut make_tuple_c96f(m, MatcherBase_string_ValuePolicy_EqMatcher_string_0::Get::<string>(m)))
            as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_string_0_367_71adf(
        this: *mut Self,
    ) -> *const MatcherBase_VTable<string, string> {
        MatcherBase_string_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_string_EqMatcher_string_ref_439_2842e(
        this: *mut Self,
        m: *mut EqMatcher<string>,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_string_0_367_71adf(this);
        MatcherBase_string_ValuePolicy_EqMatcher_string_0::Init::<string>(this, m);
    }
}

impl MatcherBase_string_view {
    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_d6a06(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    240,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, false);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_3de33(this: *const Self, os: *mut ostream) {
        if !IsTrue(!(*this).vtable_.is_null()) {
            {
                rt::temp!(t_1, GTestLog);
                GTestLog::ctor(
                    t_1.p(),
                    GTEST_FATAL,
                    c"../../third_party/googletest/src/googletest/include/gtest/gtest-matchers.h".as_ptr(),
                    246,
                );
                op_shl_char_traits_i8_i8_ptr(
                    GTestLog::GetStream(t_1.live()),
                    c"Condition vtable_ != nullptr failed. ".as_ptr(),
                );
            }
        }
        rt::known((*(*this).vtable_).describe)(this, os, true);
    }

    #[inline]
    pub unsafe fn internal_new_7198f() -> Self {
        let mut this = Self {
            base: MatcherDescriberInterface::new(),
            vtable_: std::ptr::null::<MatcherBase_string_view_VTable>(),
            buffer_: rt::zeroed!(MatcherBase_string_view_Buffer),
            _of: std::marker::PhantomData,
        };
        this.base.vptr = &raw const MatcherBase_string_view_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_void_EqMatcher_string_ref_276_304bf(
        this: *mut Self,
        m: *mut EqMatcher<string>,
    ) {
        *(this as *mut MatcherDescriberInterface) = MatcherDescriberInterface::new();
        (*this).base.vptr = &raw const MatcherBase_string_view_VTABLE.0.0.slots as *const rt::Table;
        (*this).vtable_ = std::ptr::null::<MatcherBase_string_view_VTable>();
        (*this).buffer_ = rt::zeroed!(MatcherBase_string_view_Buffer);
        // NOLINT
        Self::internal_Init_EqMatcher_string_EqMatcher_string_ref_439_d5b14(this, m);
    }

    #[inline]
    pub unsafe fn internal_dtor_1a56d(this: *mut Self) {
        (*this).base.vptr = &raw const MatcherBase_string_view_VTABLE.0.0.slots as *const rt::Table;
        Self::Destroy(this);
        MatcherDescriberInterface::dtor(this as *mut MatcherDescriberInterface);
    }

    pub unsafe fn MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_plain(
        p0: *const Self,
        p1: *const basic_string_view<i8, char_traits_i8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        Self::MatchAndExplainImpl_string_view_ref(p0, *p1, p2)
    }

    #[inline]
    pub unsafe fn DescribeImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_view_ref(
        m: *const Self,
        os: *mut ostream,
        negation: bool,
    ) {
        if negation {
            ComparisonBase::<string>::internal_DescribeNegationTo_ostream_ptr_const_14870(
                MatcherBase_string_view_ValuePolicy_EqMatcher_string_0::Get::<basic_string_view<i8, char_traits_i8>>(m)
                    as *const ComparisonBase<string>,
                os,
            );
        } else {
            ComparisonBase::<string>::internal_DescribeTo_ostream_ptr_const_de7a7(
                MatcherBase_string_view_ValuePolicy_EqMatcher_string_0::Get::<basic_string_view<i8, char_traits_i8>>(m)
                    as *const ComparisonBase<string>,
                os,
            );
        }
    }

    #[inline]
    pub unsafe fn GetDescriberImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_view_ref(
        m: *const Self,
    ) -> *const MatcherDescriberInterface {
        // If the impl is a MatcherDescriberInterface, then return it.
        // Otherwise use MatcherBase itself.
        // This allows us to implement the GetDescriber() function without support
        // from the impl, but some users really want to get their impl back when
        // they call GetDescriber().
        // We use std::get on a tuple as a workaround of not having `if constexpr`.
        *get_0_5d6f(&mut make_tuple_36b8(
            m,
            MatcherBase_string_view_ValuePolicy_EqMatcher_string_0::Get::<basic_string_view<i8, char_traits_i8>>(m),
        )) as *const MatcherDescriberInterface
    }

    #[inline]
    pub unsafe fn internal_GetVTable_ValuePolicy_EqMatcher_string_0_367_f5db4(
        this: *mut Self,
    ) -> *const MatcherBase_string_view_VTable {
        MatcherBase_string_view_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable.p()
    }

    #[inline]
    pub unsafe fn internal_Init_EqMatcher_string_EqMatcher_string_ref_439_d5b14(
        this: *mut Self,
        m: *mut EqMatcher<string>,
    ) {
        (*this).vtable_ = Self::internal_GetVTable_ValuePolicy_EqMatcher_string_0_367_f5db4(this);
        MatcherBase_string_view_ValuePolicy_EqMatcher_string_0::Init::<basic_string_view<i8, char_traits_i8>>(this, m);
    }
}

impl<T: Copy> MatcherBase<*const T, T> {
    /// Returns the describer for this matcher object; retains ownership
    /// of the describer, which is only guaranteed to be alive when
    /// this matcher object is alive.
    #[inline]
    pub unsafe fn GetDescriber(this: *const Self) -> *const MatcherDescriberInterface {
        if (*this).vtable_.is_null() {
            return std::ptr::null::<MatcherDescriberInterface>();
        }
        rt::known((*(*this).vtable_).get_describer)(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_VTable<T, U> {
    pub match_and_explain: Option<unsafe fn(*const MatcherBase<T, U>, *const U, *mut MatchResultListener) -> bool>,
    pub describe: Option<unsafe fn(*const MatcherBase<T, U>, *mut ostream, bool)>,
    /// Returns the captured object if it implements the interface, otherwise
    /// returns the MatcherBase itself.
    pub get_describer: Option<unsafe fn(*const MatcherBase<T, U>) -> *const MatcherDescriberInterface>,
    /// Called on shared instances when the reference count reaches 0.
    pub shared_destroy: Option<unsafe fn(*mut SharedPayloadBase)>,
    pub _of: std::marker::PhantomData<T>,
}

pub type MatcherBase_dd2b_VTable = MatcherBase_VTable<*const pair<u32, i32>, pair<u32, i32>>;

pub type MatcherBase_span_const_i32_ref_VTable =
    MatcherBase_VTable<*const __Cr_span_af3c9<i32, *const i32>, __Cr_span_af3c9<i32, *const i32>>;

pub type MatcherBase_span_i32_ref_VTable =
    MatcherBase_VTable<*const __Cr_span_af3c9<i32, *mut i32>, __Cr_span_af3c9<i32, *mut i32>>;

pub type MatcherBase_string_view_ref_VTable =
    MatcherBase_VTable<*const basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

pub type MatcherBase_tuple_EmbedderStackState_ref_VTable =
    MatcherBase_VTable<*const __Cr_tuple_39ed7<i32>, __Cr_tuple_39ed7<i32>>;

pub type MatcherBase_tuple_GCConfig_ref_VTable =
    MatcherBase_VTable<*const __Cr_tuple_39ed7<GCConfig>, __Cr_tuple_39ed7<GCConfig>>;

pub type MatcherBase_tuple_f64_ref_VTable = MatcherBase_VTable<*const __Cr_tuple_39ed7<f64>, __Cr_tuple_39ed7<f64>>;

pub type MatcherBase_tuple_usize_ref_VTable =
    MatcherBase_VTable<*const __Cr_tuple_39ed7<usize>, __Cr_tuple_39ed7<usize>>;

pub type MatcherBase_tuple_Isolate_ptr_ref_VTable =
    MatcherBase_VTable<*const __Cr_tuple_39ed7<*mut Isolate>, __Cr_tuple_39ed7<*mut Isolate>>;

pub type MatcherBase_tuple_Node_ptr_ref_VTable =
    MatcherBase_VTable<*const __Cr_tuple_39ed7<*mut Node>, __Cr_tuple_39ed7<*mut Node>>;

pub type MatcherBase_u32_array_ref_VTable = MatcherBase_VTable<*const [u32; 4], [u32; 4]>;

pub type MatcherBase_Local_Value_ref_VTable = MatcherBase_VTable<*const Local<Value>, Local<Value>>;

pub type MatcherBase_Vector_const_i32_ref_VTable =
    MatcherBase_VTable<*const base_Vector_d161b<i32>, base_Vector_d161b<i32>>;

pub type MatcherBase_Vector_i32_ref_VTable = MatcherBase_VTable<*const base_Vector_02473<i32>, base_Vector_02473<i32>>;

pub type MatcherBase_TNode_Context_ref_VTable = MatcherBase_VTable<*const TNode<Context>, TNode<Context>>;

pub type MatcherBase_TNode_Int32T_ref_VTable = MatcherBase_VTable<*const TNode<Int32T>, TNode<Int32T>>;

pub type MatcherBase_TNode_IntPtrT_ref_VTable = MatcherBase_VTable<*const TNode<IntPtrT>, TNode<IntPtrT>>;

pub type MatcherBase_TNode_Object_ref_VTable = MatcherBase_VTable<*const TNode<Object>, TNode<Object>>;

pub type MatcherBase_TNode_Smi_ref_VTable = MatcherBase_VTable<*const TNode<Smi>, TNode<Smi>>;

pub type MatcherBase_TNode_Uint32T_ref_VTable = MatcherBase_VTable<*const TNode<Uint32T>, TNode<Uint32T>>;

pub type MatcherBase_TNode_UintPtrT_ref_VTable = MatcherBase_VTable<*const TNode<UintPtrT>, TNode<UintPtrT>>;

pub type MatcherBase_ZoneVector_BasicBlock_ptr_ref_VTable =
    MatcherBase_VTable<*const ZoneVector<*mut BasicBlock>, ZoneVector<*mut BasicBlock>>;

pub type MatcherBase_ZoneVector_Node_ptr_ref_VTable =
    MatcherBase_VTable<*const ZoneVector<*mut Node>, ZoneVector<*mut Node>>;

pub type MatcherBase_string_view_VTable =
    MatcherBase_VTable<basic_string_view<i8, char_traits_i8>, basic_string_view<i8, char_traits_i8>>;

pub type MatcherBase_Local_Object_VTable =
    MatcherBase_VTable<Local<crate::include::v8_object::Object>, Local<crate::include::v8_object::Object>>;

pub type MatcherBase_Local_SharedArrayBuffer_VTable =
    MatcherBase_VTable<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>>;

pub type MatcherBase_FunctionRef_fn_VTable =
    MatcherBase_VTable<FunctionRef<unsafe fn(usize) -> bool>, FunctionRef<unsafe fn(usize) -> bool>>;

pub type MatcherBase_Handle_HeapObject_VTable = MatcherBase_VTable<Handle<HeapObject>, Handle<HeapObject>>;

impl<T: Copy> MatcherBase<T, i32> {
    #[inline]
    pub unsafe fn internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_91967(
        m: *const Self,
        value: i32,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<i32>::internal_MatchAndExplain_T_ostream_ptr_const_698_85e1f(
            internal_MatcherBase_ValuePolicy_60423::<T, EqMatcher<i32>>::Get::<i32>(m) as *const ComparisonBase<i32>,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl<T: Copy> MatcherBase<T, f64> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn MatchAndExplainImpl_f64_ref(m: *const Self, value: f64, listener: *mut MatchResultListener) -> bool {
        ComparisonBase::<f64>::MatchAndExplain_f64(
            internal_MatcherBase_ValuePolicy_60423::<T, EqMatcher<f64>>::Get::<f64>(m) as *const ComparisonBase<f64>,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl<T: Copy> MatcherBase<T, basic_string_view<i8, char_traits_i8>> {
    #[inline]
    pub unsafe fn MatchAndExplainImpl_string_view_ref(
        m: *const Self,
        value: basic_string_view<i8, char_traits_i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<string>::MatchAndExplain_string_view(
            internal_MatcherBase_ValuePolicy_da43b::<T, EqMatcher<string>>::Get::<basic_string_view<i8, char_traits_i8>>(
                m,
            ) as *const ComparisonBase<string>,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl<T: Copy> MatcherBase<T, u8> {
    #[inline]
    pub unsafe fn internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_5e5dd(
        m: *const Self,
        value: u8,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<u8>::internal_MatchAndExplain_T_ostream_ptr_const_698_ee0df(
            internal_MatcherBase_ValuePolicy_60423::<T, EqMatcher<u8>>::Get::<u8>(m) as *const ComparisonBase<u8>,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl<T: Copy> MatcherBase<T, u32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn MatchAndExplainImpl_u32_ref(m: *const Self, value: u32, listener: *mut MatchResultListener) -> bool {
        ComparisonBase::<u32>::MatchAndExplain_u32(
            internal_MatcherBase_ValuePolicy_60423::<T, EqMatcher<u32>>::Get::<u32>(m) as *const ComparisonBase<u32>,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl<T: Copy, U: Copy> MatcherBase<T, *mut U> {
    #[inline]
    pub unsafe fn internal_MatchAndExplainImpl_T_T_MatchResultListener_ptr_328_6e0ff(
        m: *const Self,
        value: *mut U,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<*mut U>::internal_MatchAndExplain_T_ostream_ptr_const_698_d54c7(
            internal_MatcherBase_ValuePolicy_60423::<T, EqMatcher<*mut U>>::Get::<*mut U>(m)
                as *const ComparisonBase<*mut U>,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl<T: Copy> MatcherBase<T, *mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn MatchAndExplainImpl_Node_ptr_ref(
        m: *const Self,
        value: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<*mut rt::c_void>::MatchAndExplain_Node_ptr(
            internal_MatcherBase_ValuePolicy_60423::<T, EqMatcher<*mut rt::c_void>>::Get::<*mut Node>(m)
                as *const ComparisonBase<*mut rt::c_void>,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl MatcherBase<*mut Node, *mut Node> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn MatchAndExplainImpl_MatcherBase_Node_ptr_ref<T: Copy>(
        m: *const Self,
        value: *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        ComparisonBase::<TNode<T>>::MatchAndExplain_Node_ptr_ref(
            internal_MatcherBase_ValuePolicy_60423::<*mut Node, EqMatcher<TNode<T>>>::Get::<*mut Node>(m)
                as *const ComparisonBase<TNode<T>>,
            value,
            MatchResultListener::stream(listener),
        )
    }
}

impl<T: Copy> MatcherBase<T, T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn MatchAndExplainImpl_335(m: *const Self, value: T, listener: *mut MatchResultListener) -> bool {
        let this_1 = internal_MatcherBase_ValuePolicy_88fbf::<T, *const MatcherInterface<T>>::Get::<T>(m);
        ((**(this_1 as *const *const MatcherInterface_vtable<T>)).MatchAndExplain)(this_1, value, listener)
    }
}

pub static MatcherBase_string_view_ref_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable: rt::Const<MatcherBase_string_view_ref_VTable> = rt::Const::new(MatcherBase_string_view_ref_VTable { match_and_explain: Some(MatcherBase_string_view_ref::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_plain_MatcherBase_string_view_ref_ref), describe: Some(MatcherBase_string_view_ref::DescribeImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_view_ref_ref), get_describer: Some(MatcherBase_string_view_ref::GetDescriberImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_view_ref_ref), shared_destroy: Some(SharedPayload::<EqMatcher<string>>::internal_Destroy_SharedPayloadBase_ptr_5401b), _of: std::marker::PhantomData });

pub static MatcherBase_string_view_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable: rt::Const<
    MatcherBase_string_view_VTable,
> = rt::Const::new(MatcherBase_string_view_VTable {
    match_and_explain: Some(MatcherBase_string_view::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_plain),
    describe: Some(MatcherBase_string_view::DescribeImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_view_ref),
    get_describer: Some(
        MatcherBase_string_view::GetDescriberImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_view_ref,
    ),
    shared_destroy: Some(SharedPayload::<EqMatcher<string>>::internal_Destroy_SharedPayloadBase_ptr_5401b),
    _of: std::marker::PhantomData,
});

pub static MatcherBase_string_ref_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable: rt::Const<MatcherBase_VTable<*const string, string>> = rt::Const::new(MatcherBase_VTable::<*const string, string> { match_and_explain: Some(MatcherBase::<*const string, string>::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_ref_ref), describe: Some(MatcherBase::<*const string, string>::DescribeImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_ref_ref), get_describer: Some(MatcherBase::<*const string, string>::GetDescriberImpl_ValuePolicy_EqMatcher_string_0_MatcherBase_string_ref_ref), shared_destroy: Some(SharedPayload::<EqMatcher<string>>::internal_Destroy_SharedPayloadBase_ptr_5401b), _of: std::marker::PhantomData });

pub static MatcherBase_string_GetVTable_ValuePolicy_EqMatcher_string_0_kVTable: rt::Const<
    MatcherBase_VTable<string, string>,
> = rt::Const::new(MatcherBase_VTable::<string, string> {
    match_and_explain: Some(MatcherBase::<string, string>::MatchAndExplainImpl_ValuePolicy_EqMatcher_string_0),
    describe: Some(MatcherBase::<string, string>::DescribeImpl_ValuePolicy_EqMatcher_string_0),
    get_describer: Some(MatcherBase::<string, string>::GetDescriberImpl_ValuePolicy_EqMatcher_string_0),
    shared_destroy: Some(SharedPayload::<EqMatcher<string>>::internal_Destroy_SharedPayloadBase_ptr_5401b),
    _of: std::marker::PhantomData,
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBase_Buffer<T> {
    /// Add some types to give Buffer some common alignment/size use cases.
    pub ptr: *mut rt::c_void,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> MatcherBase_Buffer<T> {
    #[inline(always)]
    pub unsafe fn d(&self) -> *mut f64 { &raw const *self as *mut f64 }

    #[inline(always)]
    pub unsafe fn i(&self) -> *mut isize { &raw const *self as *mut isize }

    /// And add one for the out-of-line cases.
    #[inline(always)]
    pub unsafe fn shared(&self) -> *mut *mut SharedPayloadBase { &raw const *self as *mut *mut SharedPayloadBase }
}

pub type MatcherBase_dd2b_Buffer = MatcherBase_Buffer<*const pair<u32, i32>>;

pub type MatcherBase_span_const_i32_ref_Buffer = MatcherBase_Buffer<*const __Cr_span_af3c9<i32, *const i32>>;

pub type MatcherBase_span_i32_ref_Buffer = MatcherBase_Buffer<*const __Cr_span_af3c9<i32, *mut i32>>;

pub type MatcherBase_string_view_ref_Buffer = MatcherBase_Buffer<*const basic_string_view<i8, char_traits_i8>>;

pub type MatcherBase_string_view_Buffer = MatcherBase_Buffer<basic_string_view<i8, char_traits_i8>>;

pub type MatcherBase_FunctionRef_fn_Buffer = MatcherBase_Buffer<FunctionRef<unsafe fn(usize) -> bool>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MatcherBase_ValuePolicy_60423<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

pub type MatcherBase_EmbedderStackState_ref_ValuePolicy_EqMatcher_EmbedderStackState_1 =
    internal_MatcherBase_ValuePolicy_60423<*const i32, EqMatcher<i32>>;

pub type MatcherBase_f64_ref_ValuePolicy_EqMatcher_f64_1 =
    internal_MatcherBase_ValuePolicy_60423<*const f64, EqMatcher<f64>>;

pub type MatcherBase_dd2b_ValuePolicy_380a =
    internal_MatcherBase_ValuePolicy_60423<*const pair<u32, i32>, EqMatcher_pair_const_UseCounterFeature_i32>;

pub type MatcherBase_string_ref_ValuePolicy_EqMatcher_const_i8_ptr_1 =
    internal_MatcherBase_ValuePolicy_60423<*const string, EqMatcher<*const i8>>;

pub type MatcherBase_tuple_GCConfig_ref_ValuePolicy_AnythingMatcher_1 =
    internal_MatcherBase_ValuePolicy_60423<*const __Cr_tuple_39ed7<GCConfig>, AnythingMatcher>;

pub type MatcherBase_tuple_f64_ref_ValuePolicy_AnythingMatcher_1 =
    internal_MatcherBase_ValuePolicy_60423<*const __Cr_tuple_39ed7<f64>, AnythingMatcher>;

pub type MatcherBase_tuple_usize_ref_ValuePolicy_AnythingMatcher_1 =
    internal_MatcherBase_ValuePolicy_60423<*const __Cr_tuple_39ed7<usize>, AnythingMatcher>;

pub type MatcherBase_tuple_Isolate_ptr_ref_ValuePolicy_AnythingMatcher_1 =
    internal_MatcherBase_ValuePolicy_60423<*const __Cr_tuple_39ed7<*mut Isolate>, AnythingMatcher>;

pub type MatcherBase_tuple_Node_ptr_ref_ValuePolicy_AnythingMatcher_1 =
    internal_MatcherBase_ValuePolicy_60423<*const __Cr_tuple_39ed7<*mut Node>, AnythingMatcher>;

pub type MatcherBase_u8_ref_ValuePolicy_EqMatcher_u8_1 =
    internal_MatcherBase_ValuePolicy_60423<*const u8, EqMatcher<u8>>;

pub type MatcherBase_u32_ref_ValuePolicy_EqMatcher_u32_1 =
    internal_MatcherBase_ValuePolicy_60423<*const u32, EqMatcher<u32>>;

pub type MatcherBase_usize_ref_ValuePolicy_EqMatcher_u32_1 =
    internal_MatcherBase_ValuePolicy_60423<*const usize, EqMatcher<u32>>;

pub type MatcherBase_u16_ref_ValuePolicy_EqMatcher_u16_1 =
    internal_MatcherBase_ValuePolicy_60423<*const u16, EqMatcher<u16>>;

pub type MatcherBase_f64_ValuePolicy_EqMatcher_f64_1 = internal_MatcherBase_ValuePolicy_60423<f64, EqMatcher<f64>>;

pub type MatcherBase_f32_ValuePolicy_EqMatcher_f32_1 = internal_MatcherBase_ValuePolicy_60423<f32, EqMatcher<f32>>;

pub type MatcherBase_i32_ValuePolicy_EqMatcher_i32_1 = internal_MatcherBase_ValuePolicy_60423<i32, EqMatcher<i32>>;

pub type MatcherBase_isize_ValuePolicy_EqMatcher_isize_1 =
    internal_MatcherBase_ValuePolicy_60423<isize, EqMatcher<isize>>;

pub type MatcherBase_u32_ValuePolicy_EqMatcher_u32_1 = internal_MatcherBase_ValuePolicy_60423<u32, EqMatcher<u32>>;

pub type MatcherBase_usize_ValuePolicy_EqMatcher_usize_1 =
    internal_MatcherBase_ValuePolicy_60423<usize, EqMatcher<usize>>;

pub type MatcherBase_Isolate_ptr_ValuePolicy_EqMatcher_Isolate_ptr_1 =
    internal_MatcherBase_ValuePolicy_60423<*mut Isolate, EqMatcher<*mut Isolate>>;

pub type MatcherBase_Local_Object_ValuePolicy_AnythingMatcher_1 =
    internal_MatcherBase_ValuePolicy_60423<Local<crate::include::v8_object::Object>, AnythingMatcher>;

pub type MatcherBase_Local_SharedArrayBuffer_ValuePolicy_3a53 =
    internal_MatcherBase_ValuePolicy_60423<Local<SharedArrayBuffer>, EqMatcher<Local<SharedArrayBuffer>>>;

pub type MatcherBase_ExternalReference_ValuePolicy_EqMatcher_ExternalReference_1 =
    internal_MatcherBase_ValuePolicy_60423<ExternalReference, EqMatcher<ExternalReference>>;

pub type MatcherBase_Handle_HeapObject_ValuePolicy_EqMatcher_Handle_HeapObject_1 =
    internal_MatcherBase_ValuePolicy_60423<Handle<HeapObject>, EqMatcher<Handle<HeapObject>>>;

pub type MatcherBase_MachineRepresentation_ValuePolicy_6b90 = internal_MatcherBase_ValuePolicy_60423<u8, EqMatcher<u8>>;

pub type MatcherBase_MachineType_ValuePolicy_EqMatcher_MachineType_1 =
    internal_MatcherBase_ValuePolicy_60423<MachineType, EqMatcher<MachineType>>;

pub type MatcherBase_BasicBlock_ptr_ref_ValuePolicy_EqMatcher_BasicBlock_ptr_1 =
    internal_MatcherBase_ValuePolicy_60423<*const *mut BasicBlock, EqMatcher<*mut BasicBlock>>;

pub type MatcherBase_Node_ptr_ValuePolicy_EqMatcher_mutrtcvoid_1 =
    internal_MatcherBase_ValuePolicy_60423<*mut Node, EqMatcher<*mut rt::c_void>>;

pub type MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Context_1 =
    internal_MatcherBase_ValuePolicy_60423<*mut Node, EqMatcher<TNode<Context>>>;

pub type MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_HeapObject_1 =
    internal_MatcherBase_ValuePolicy_60423<*mut Node, EqMatcher<TNode<HeapObject>>>;

pub type MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_IntPtrT_1 =
    internal_MatcherBase_ValuePolicy_60423<*mut Node, EqMatcher<TNode<IntPtrT>>>;

pub type MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Object_1 =
    internal_MatcherBase_ValuePolicy_60423<*mut Node, EqMatcher<TNode<Object>>>;

pub type MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Uint32T_1 =
    internal_MatcherBase_ValuePolicy_60423<*mut Node, EqMatcher<TNode<Uint32T>>>;

pub type MatcherBase_Node_ptr_ValuePolicy_EqMatcher_TNode_Word32T_1 =
    internal_MatcherBase_ValuePolicy_60423<*mut Node, EqMatcher<TNode<Word32T>>>;

pub type MatcherBase_Node_ptr_ValuePolicy_EqMatcher_Node_ptr_1 =
    internal_MatcherBase_ValuePolicy_60423<*mut Node, EqMatcher<*mut Node>>;

pub type MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_mutrtcvoid_1 =
    internal_MatcherBase_ValuePolicy_60423<*const *mut Node, EqMatcher<*mut rt::c_void>>;

pub type MatcherBase_Node_ptr_ref_ValuePolicy_EqMatcher_Node_ptr_1 =
    internal_MatcherBase_ValuePolicy_60423<*const *mut Node, EqMatcher<*mut Node>>;

pub type MatcherBase_StoreRepresentation_ValuePolicy_EqMatcher_StoreRepresentation_1 =
    internal_MatcherBase_ValuePolicy_60423<StoreRepresentation, EqMatcher<StoreRepresentation>>;

impl<T: Copy, M: Copy> internal_MatcherBase_ValuePolicy_60423<T, M> {
    #[inline]
    pub unsafe fn Get<U: Copy>(m: *const MatcherBase<T, U>) -> *const M {
        // When inlined along with Init, need to be explicit to avoid violating
        // strict aliasing rules.
        let ptr = &raw const (*m).buffer_ as *const M;
        ptr
    }
}

impl<T: Copy, U: Copy> internal_MatcherBase_ValuePolicy_60423<T, EqMatcher<U>> {
    #[inline]
    pub unsafe fn Init<V: Copy>(m: *mut MatcherBase<T, V>, impl_: EqMatcher<U>) {
        rt::new_at(&raw mut (*m).buffer_ as *mut EqMatcher<U>, impl_);
    }
}

impl<T: Copy> internal_MatcherBase_ValuePolicy_60423<T, AnythingMatcher> {
    #[inline]
    pub unsafe fn Init_AnythingMatcher<U: Copy>(m: *mut MatcherBase<T, U>, impl_: AnythingMatcher) {
        &raw mut (*m).buffer_ as *mut AnythingMatcher;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MatcherBase_ValuePolicy_da43b<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

pub type MatcherBase_string_ref_ValuePolicy_EqMatcher_string_0 =
    internal_MatcherBase_ValuePolicy_da43b<*const string, EqMatcher<string>>;

pub type MatcherBase_string_view_ref_ValuePolicy_EqMatcher_string_0 =
    internal_MatcherBase_ValuePolicy_da43b<*const basic_string_view<i8, char_traits_i8>, EqMatcher<string>>;

pub type MatcherBase_string_ValuePolicy_EqMatcher_string_0 =
    internal_MatcherBase_ValuePolicy_da43b<string, EqMatcher<string>>;

pub type MatcherBase_string_view_ValuePolicy_EqMatcher_string_0 =
    internal_MatcherBase_ValuePolicy_da43b<basic_string_view<i8, char_traits_i8>, EqMatcher<string>>;

pub type MatcherBase_FieldAccess_ValuePolicy_EqMatcher_FieldAccess_0 =
    internal_MatcherBase_ValuePolicy_da43b<FieldAccess, EqMatcher<FieldAccess>>;

impl<T: Copy, U: Copy> internal_MatcherBase_ValuePolicy_da43b<T, EqMatcher<U>> {
    #[inline]
    pub unsafe fn Get<V: Copy>(m: *const MatcherBase<T, V>) -> *const EqMatcher<U> {
        &raw const (*(*(*m).buffer_.shared() as *mut SharedPayload<EqMatcher<U>>)).value
    }
}

impl<T: Copy> internal_MatcherBase_ValuePolicy_da43b<T, EqMatcher<string>> {
    #[inline]
    pub unsafe fn Init<U: Copy>(m: *mut MatcherBase<T, U>, arg: *mut EqMatcher<string>) {
        let p_1 =
            rt::operator_new(size_of::<SharedPayload<EqMatcher<string>>>()) as *mut SharedPayload<EqMatcher<string>>;
        SharedPayload::<EqMatcher<string>>::internal_ctor_EqMatcher_string_ref_1f939(p_1, arg);
        *(*m).buffer_.shared() = p_1 as *mut SharedPayloadBase;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MatcherBase_ValuePolicy_88fbf<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

pub type MatcherBase_i8_ptr_ref_ValuePolicy_ca0b =
    internal_MatcherBase_ValuePolicy_88fbf<*const *mut i8, *const MatcherInterface<*const *mut i8>>;

pub type MatcherBase_f64_ref_ValuePolicy_300e =
    internal_MatcherBase_ValuePolicy_88fbf<*const f64, *const MatcherInterface<*const f64>>;

pub type MatcherBase_i32_ref_ValuePolicy_d6da =
    internal_MatcherBase_ValuePolicy_88fbf<*const i32, *const MatcherInterface<*const i32>>;

pub type MatcherBase_map_UseCounterFeature_i32_ref_ValuePolicy_165a =
    internal_MatcherBase_ValuePolicy_88fbf<*const map_u32_i32, *const MatcherInterface<*const map_u32_i32>>;

pub type MatcherBase_span_const_i32_ref_ValuePolicy_9eca = internal_MatcherBase_ValuePolicy_88fbf<
    *const __Cr_span_af3c9<i32, *const i32>,
    *const MatcherInterface_span_const_i32_ref,
>;

pub type MatcherBase_span_i32_ref_ValuePolicy_0a41 =
    internal_MatcherBase_ValuePolicy_88fbf<*const __Cr_span_af3c9<i32, *mut i32>, *const MatcherInterface_span_i32_ref>;

pub type MatcherBase_string_ref_ValuePolicy_c6c1 =
    internal_MatcherBase_ValuePolicy_88fbf<*const string, *const MatcherInterface<*const string>>;

pub type MatcherBase_unique_ptr_Task_ref_ValuePolicy_588c = internal_MatcherBase_ValuePolicy_88fbf<
    *const __Cr_unique_ptr_Task_abff1,
    *const MatcherInterface<*const __Cr_unique_ptr_Task_abff1>,
>;

pub type MatcherBase_unordered_set_string_ref_ValuePolicy_b105 = internal_MatcherBase_ValuePolicy_88fbf<
    *const unordered_set_string,
    *const MatcherInterface<*const unordered_set_string>,
>;

pub type MatcherBase_vector_i32_ref_ValuePolicy_5312 =
    internal_MatcherBase_ValuePolicy_88fbf<*const vector_i32, *const MatcherInterface<*const vector_i32>>;

pub type MatcherBase_vector_string_ref_ValuePolicy_9315 =
    internal_MatcherBase_ValuePolicy_88fbf<*const vector_string, *const MatcherInterface<*const vector_string>>;

pub type MatcherBase_vector_u8_ref_ValuePolicy_b07c =
    internal_MatcherBase_ValuePolicy_88fbf<*const vector_JsType, *const MatcherInterface<*const vector_JsType>>;

pub type MatcherBase_vector_u16_ref_ValuePolicy_65a0 =
    internal_MatcherBase_ValuePolicy_88fbf<*const vector_u16, *const MatcherInterface<*const vector_u16>>;

pub type MatcherBase_u32_array_ref_ValuePolicy_36c0 =
    internal_MatcherBase_ValuePolicy_88fbf<*const [u32; 4], *const MatcherInterface<*const [u32; 4]>>;

pub type MatcherBase_Local_Value_ref_ValuePolicy_c088 =
    internal_MatcherBase_ValuePolicy_88fbf<*const Local<Value>, *const MatcherInterface<*const Local<Value>>>;

pub type MatcherBase_Vector_const_i32_ref_ValuePolicy_0de7 = internal_MatcherBase_ValuePolicy_88fbf<
    *const base_Vector_d161b<i32>,
    *const MatcherInterface<*const base_Vector_d161b<i32>>,
>;

pub type MatcherBase_Vector_i32_ref_ValuePolicy_35c7 = internal_MatcherBase_ValuePolicy_88fbf<
    *const base_Vector_02473<i32>,
    *const MatcherInterface<*const base_Vector_02473<i32>>,
>;

pub type MatcherBase_TNode_Context_ref_ValuePolicy_710f =
    internal_MatcherBase_ValuePolicy_88fbf<*const TNode<Context>, *const MatcherInterface<*const TNode<Context>>>;

pub type MatcherBase_TNode_Int32T_ref_ValuePolicy_1ada =
    internal_MatcherBase_ValuePolicy_88fbf<*const TNode<Int32T>, *const MatcherInterface<*const TNode<Int32T>>>;

pub type MatcherBase_TNode_IntPtrT_ref_ValuePolicy_b826 =
    internal_MatcherBase_ValuePolicy_88fbf<*const TNode<IntPtrT>, *const MatcherInterface<*const TNode<IntPtrT>>>;

pub type MatcherBase_TNode_Object_ref_ValuePolicy_2ff1 =
    internal_MatcherBase_ValuePolicy_88fbf<*const TNode<Object>, *const MatcherInterface<*const TNode<Object>>>;

pub type MatcherBase_TNode_Smi_ref_ValuePolicy_adb2 =
    internal_MatcherBase_ValuePolicy_88fbf<*const TNode<Smi>, *const MatcherInterface<*const TNode<Smi>>>;

pub type MatcherBase_TNode_Uint32T_ref_ValuePolicy_f678 =
    internal_MatcherBase_ValuePolicy_88fbf<*const TNode<Uint32T>, *const MatcherInterface<*const TNode<Uint32T>>>;

pub type MatcherBase_TNode_UintPtrT_ref_ValuePolicy_eb60 =
    internal_MatcherBase_ValuePolicy_88fbf<*const TNode<UintPtrT>, *const MatcherInterface<*const TNode<UintPtrT>>>;

pub type MatcherBase_ZoneVector_BasicBlock_ptr_ref_ValuePolicy_dd1d = internal_MatcherBase_ValuePolicy_88fbf<
    *const ZoneVector<*mut BasicBlock>,
    *const MatcherInterface<*const ZoneVector<*mut BasicBlock>>,
>;

pub type MatcherBase_ZoneVector_Node_ptr_ref_ValuePolicy_6f50 = internal_MatcherBase_ValuePolicy_88fbf<
    *const ZoneVector<*mut Node>,
    *const MatcherInterface<*const ZoneVector<*mut Node>>,
>;

pub type MatcherBase_BasicBlock_ref_ValuePolicy_3cca =
    internal_MatcherBase_ValuePolicy_88fbf<*const BasicBlock, *const MatcherInterface<*const BasicBlock>>;

pub type MatcherBase_Inputs_ref_ValuePolicy_d4d2 =
    internal_MatcherBase_ValuePolicy_88fbf<*const Node_Inputs, *const MatcherInterface<*const Node_Inputs>>;

pub type MatcherBase_Uses_ref_ValuePolicy_80fd =
    internal_MatcherBase_ValuePolicy_88fbf<*const Node_Uses, *const MatcherInterface<*const Node_Uses>>;

pub type MatcherBase_BitMask_u32_16_ref_ValuePolicy_b5b5 =
    internal_MatcherBase_ValuePolicy_88fbf<*const BitMask_u32_16, *const MatcherInterface<*const BitMask_u32_16>>;

pub type MatcherBase_BitMask_usize_8_3_ref_ValuePolicy_170d =
    internal_MatcherBase_ValuePolicy_88fbf<*const BitMask_usize_8_3, *const MatcherInterface<*const BitMask_usize_8_3>>;

pub type MatcherBase_Status_ref_ValuePolicy_6bab =
    internal_MatcherBase_ValuePolicy_88fbf<*const Status, *const MatcherInterface<*const Status>>;

pub type MatcherBase_GCConfig_ValuePolicy_6bc2 =
    internal_MatcherBase_ValuePolicy_88fbf<GCConfig, *const MatcherInterface<*const GCConfig>>;

pub type MatcherBase_f64_ValuePolicy_595d =
    internal_MatcherBase_ValuePolicy_88fbf<f64, *const MatcherInterface<*const f64>>;

pub type MatcherBase_f64_ValuePolicy_const_MatcherInterface_f64_ptr_1 =
    internal_MatcherBase_ValuePolicy_88fbf<f64, *const MatcherInterface<f64>>;

pub type MatcherBase_f32_ValuePolicy_4457 =
    internal_MatcherBase_ValuePolicy_88fbf<f32, *const MatcherInterface<*const f32>>;

pub type MatcherBase_Node_ptr_ValuePolicy_f546 =
    internal_MatcherBase_ValuePolicy_88fbf<*mut Node, *const MatcherInterface<*mut Node>>;

pub type MatcherBase_Node_ptr_ValuePolicy_8422 =
    internal_MatcherBase_ValuePolicy_88fbf<*mut Node, *const MatcherInterface<*const *mut Node>>;

pub type MatcherBase_Node_ptr_ref_ValuePolicy_71c5 =
    internal_MatcherBase_ValuePolicy_88fbf<*const *mut Node, *const MatcherInterface<*const *mut Node>>;

pub type MatcherBase_Status_ValuePolicy_3652 =
    internal_MatcherBase_ValuePolicy_88fbf<Status, *const MatcherInterface<Status>>;

impl<T: Copy, U: Copy> internal_MatcherBase_ValuePolicy_88fbf<T, *const MatcherInterface<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Get<V: Copy>(m: *const MatcherBase<T, V>) -> *const MatcherInterface<U> {
        (*(*(*m).buffer_.shared() as *mut SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<U>>>)).value.op_deref()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn Init<V: Copy>(m: *mut MatcherBase<T, V>, impl_: *const MatcherInterface<U>)
    where
        __Cr_unique_ptr_b9cf3<MatcherInterface<U>>: rt::Destroy,
    {
        *(*m).buffer_.shared() = rt::new_at(
            rt::operator_new(size_of::<SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<U>>>>())
                as *mut SharedPayload<__Cr_unique_ptr_b9cf3<MatcherInterface<U>>>,
            SharedPayload::<__Cr_unique_ptr_b9cf3<MatcherInterface<U>>>::new(
                &mut rt::scoped(__Cr_unique_ptr_b9cf3::<MatcherInterface<U>>::new_165(impl_)).0,
            ),
        ) as *mut SharedPayloadBase;
    }
}

/// A Matcher<T> is a copyable and IMMUTABLE (except by assignment)
/// object that can check whether a value of type T matches.  The
/// implementation of Matcher<T> is just a std::shared_ptr to const
/// MatcherInterface<T>.  Don't inherit from Matcher!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher<A0, T> {
    pub base: MatcherBase<A0, T>,
    pub _of: std::marker::PhantomData<A0>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_vtable<A0, T> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub DescribeTo: unsafe fn(*const T, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const T, *mut ostream),
    pub _of: std::marker::PhantomData<A0>,
}

pub type Matcher_i8_ptr_ref_vtable = Matcher_vtable<*const *mut i8, Matcher<*const *mut i8, *mut i8>>;

pub type Matcher_EmbedderStackState_ref_vtable =
    Matcher_vtable<*const EmbedderStackState, Matcher<*const EmbedderStackState, EmbedderStackState>>;

impl<A0: Copy, T: Copy> Matcher<A0, T> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase::<A0, T>::op_assign(this as *mut MatcherBase<A0, T>, p1 as *mut MatcherBase<A0, T>);
        this
    }
}

pub type Matcher_f64_ref_vtable = Matcher_vtable<*const f64, Matcher<*const f64, f64>>;

pub type Matcher_map_UseCounterFeature_i32_ref_vtable =
    Matcher_vtable<*const map_u32_i32, Matcher<*const map_u32_i32, map_u32_i32>>;

pub type Matcher_f37d = Matcher<*const pair<u32, i32>, pair<u32, i32>>;

pub type Matcher_f37d_vtable = Matcher_vtable<*const pair<u32, i32>, Matcher_f37d>;

pub type Matcher_span_const_i32_ref =
    Matcher<*const __Cr_span_af3c9<i32, *const i32>, __Cr_span_af3c9<i32, *const i32>>;

pub type Matcher_span_const_i32_ref_vtable =
    Matcher_vtable<*const __Cr_span_af3c9<i32, *const i32>, Matcher_span_const_i32_ref>;

pub type Matcher_span_i32_ref = Matcher<*const __Cr_span_af3c9<i32, *mut i32>, __Cr_span_af3c9<i32, *mut i32>>;

pub type Matcher_span_i32_ref_vtable = Matcher_vtable<*const __Cr_span_af3c9<i32, *mut i32>, Matcher_span_i32_ref>;

pub type Matcher_tuple_ref_vtable =
    Matcher_vtable<*const __Cr_tuple_ae173, Matcher<*const __Cr_tuple_ae173, __Cr_tuple_ae173>>;

pub type Matcher_tuple_EmbedderStackState_ref = Matcher<*const __Cr_tuple_39ed7<i32>, __Cr_tuple_39ed7<i32>>;

pub type Matcher_tuple_GCConfig_ref = Matcher<*const __Cr_tuple_39ed7<GCConfig>, __Cr_tuple_39ed7<GCConfig>>;

pub type Matcher_tuple_GCConfig_ref_vtable =
    Matcher_vtable<*const __Cr_tuple_39ed7<GCConfig>, Matcher_tuple_GCConfig_ref>;

pub type Matcher_tuple_f64_ref = Matcher<*const __Cr_tuple_39ed7<f64>, __Cr_tuple_39ed7<f64>>;

pub type Matcher_tuple_f64_ref_vtable = Matcher_vtable<*const __Cr_tuple_39ed7<f64>, Matcher_tuple_f64_ref>;

#[cfg(feature = "unittests")]
pub type Matcher_d043_vtable = Matcher_vtable<
    *const tuple_unique_ptr_Task_e724,
    Matcher<*const tuple_unique_ptr_Task_e724, tuple_unique_ptr_Task_e724>,
>;

pub type Matcher_tuple_usize_ref = Matcher<*const __Cr_tuple_39ed7<usize>, __Cr_tuple_39ed7<usize>>;

pub type Matcher_tuple_usize_ref_vtable = Matcher_vtable<*const __Cr_tuple_39ed7<usize>, Matcher_tuple_usize_ref>;

#[cfg(feature = "unittests")]
pub type Matcher_tuple_Isolate_ptr_u32_ref_vtable =
    Matcher_vtable<*const tuple_Isolate_ptr_u32, Matcher<*const tuple_Isolate_ptr_u32, tuple_Isolate_ptr_u32>>;

#[cfg(feature = "unittests")]
pub type Matcher_aa53_vtable = Matcher_vtable<
    *const tuple_Isolate_ptr_Local_Object,
    Matcher<*const tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_Local_Object>,
>;

#[cfg(feature = "unittests")]
pub type Matcher_5065_vtable =
    Matcher_vtable<*const tuple_Isolate_ptr_8b82, Matcher<*const tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_8b82>>;

pub type Matcher_tuple_Isolate_ptr_ref = Matcher<*const __Cr_tuple_39ed7<*mut Isolate>, __Cr_tuple_39ed7<*mut Isolate>>;

pub type Matcher_tuple_Isolate_ptr_ref_vtable =
    Matcher_vtable<*const __Cr_tuple_39ed7<*mut Isolate>, Matcher_tuple_Isolate_ptr_ref>;

#[cfg(feature = "unittests")]
pub type Matcher_ce2f_vtable =
    Matcher_vtable<*const tuple_Node_ptr_458a, Matcher<*const tuple_Node_ptr_458a, tuple_Node_ptr_458a>>;

pub type Matcher_tuple_Node_ptr_Node_ptr_ref_vtable =
    Matcher_vtable<*const tuple_Node_ptr_Node_ptr, Matcher<*const tuple_Node_ptr_Node_ptr, tuple_Node_ptr_Node_ptr>>;

pub type Matcher_tuple_Node_ptr_ref = Matcher<*const __Cr_tuple_39ed7<*mut Node>, __Cr_tuple_39ed7<*mut Node>>;

pub type Matcher_tuple_Node_ptr_ref_vtable =
    Matcher_vtable<*const __Cr_tuple_39ed7<*mut Node>, Matcher_tuple_Node_ptr_ref>;

pub type Matcher_unique_ptr_Task_ref_vtable = Matcher_vtable<
    *const __Cr_unique_ptr_Task_abff1,
    Matcher<*const __Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>,
>;

pub type Matcher_unordered_set_string_ref_vtable =
    Matcher_vtable<*const unordered_set_string, Matcher<*const unordered_set_string, unordered_set_string>>;

pub type Matcher_vector_i32_ref_vtable = Matcher_vtable<*const vector_i32, Matcher<*const vector_i32, vector_i32>>;

pub type Matcher_vector_string_ref_vtable =
    Matcher_vtable<*const vector_string, Matcher<*const vector_string, vector_string>>;

pub type Matcher_vector_u8_ref_vtable =
    Matcher_vtable<*const vector_JsType, Matcher<*const vector_JsType, vector_JsType>>;

pub type Matcher_vector_u16_ref_vtable = Matcher_vtable<*const vector_u16, Matcher<*const vector_u16, vector_u16>>;

pub type Matcher_u8_ref_vtable = Matcher_vtable<*const u8, Matcher<*const u8, u8>>;

pub type Matcher_u32_ref_vtable = Matcher_vtable<*const u32, Matcher<*const u32, u32>>;

pub type Matcher_u32_array_ref = Matcher<*const [u32; 4], [u32; 4]>;

pub type Matcher_u32_array_ref_vtable = Matcher_vtable<*const [u32; 4], Matcher_u32_array_ref>;

pub type Matcher_usize_ref_vtable = Matcher_vtable<*const usize, Matcher<*const usize, usize>>;

pub type Matcher_u16_ref_vtable = Matcher_vtable<*const u16, Matcher<*const u16, u16>>;

pub type Matcher_Local_Value_ref = Matcher<*const Local<Value>, Local<Value>>;

pub type Matcher_Local_Value_ref_vtable = Matcher_vtable<*const Local<Value>, Matcher_Local_Value_ref>;

pub type Matcher_SourceLocation_ref_vtable =
    Matcher_vtable<*const SourceLocation, Matcher<*const SourceLocation, SourceLocation>>;

pub type Matcher_Vector_const_i32_ref = Matcher<*const base_Vector_d161b<i32>, base_Vector_d161b<i32>>;

pub type Matcher_Vector_const_i32_ref_vtable =
    Matcher_vtable<*const base_Vector_d161b<i32>, Matcher_Vector_const_i32_ref>;

pub type Matcher_Vector_i32_ref = Matcher<*const base_Vector_02473<i32>, base_Vector_02473<i32>>;

pub type Matcher_Vector_i32_ref_vtable = Matcher_vtable<*const base_Vector_02473<i32>, Matcher_Vector_i32_ref>;

pub type Matcher_TNode_Context_ref = Matcher<*const TNode<Context>, TNode<Context>>;

pub type Matcher_TNode_Context_ref_vtable = Matcher_vtable<*const TNode<Context>, Matcher_TNode_Context_ref>;

pub type Matcher_TNode_Int32T_ref = Matcher<*const TNode<Int32T>, TNode<Int32T>>;

pub type Matcher_TNode_Int32T_ref_vtable = Matcher_vtable<*const TNode<Int32T>, Matcher_TNode_Int32T_ref>;

pub type Matcher_TNode_IntPtrT_ref = Matcher<*const TNode<IntPtrT>, TNode<IntPtrT>>;

pub type Matcher_TNode_IntPtrT_ref_vtable = Matcher_vtable<*const TNode<IntPtrT>, Matcher_TNode_IntPtrT_ref>;

pub type Matcher_TNode_Object_ref = Matcher<*const TNode<Object>, TNode<Object>>;

pub type Matcher_TNode_Object_ref_vtable = Matcher_vtable<*const TNode<Object>, Matcher_TNode_Object_ref>;

pub type Matcher_TNode_Smi_ref = Matcher<*const TNode<Smi>, TNode<Smi>>;

pub type Matcher_TNode_Smi_ref_vtable = Matcher_vtable<*const TNode<Smi>, Matcher_TNode_Smi_ref>;

pub type Matcher_TNode_Uint32T_ref = Matcher<*const TNode<Uint32T>, TNode<Uint32T>>;

pub type Matcher_TNode_Uint32T_ref_vtable = Matcher_vtable<*const TNode<Uint32T>, Matcher_TNode_Uint32T_ref>;

pub type Matcher_TNode_UintPtrT_ref = Matcher<*const TNode<UintPtrT>, TNode<UintPtrT>>;

pub type Matcher_TNode_UintPtrT_ref_vtable = Matcher_vtable<*const TNode<UintPtrT>, Matcher_TNode_UintPtrT_ref>;

pub type Matcher_ZoneVector_BasicBlock_ptr_ref =
    Matcher<*const ZoneVector<*mut BasicBlock>, ZoneVector<*mut BasicBlock>>;

pub type Matcher_ZoneVector_BasicBlock_ptr_ref_vtable =
    Matcher_vtable<*const ZoneVector<*mut BasicBlock>, Matcher_ZoneVector_BasicBlock_ptr_ref>;

pub type Matcher_ZoneVector_Node_ptr_ref = Matcher<*const ZoneVector<*mut Node>, ZoneVector<*mut Node>>;

pub type Matcher_ZoneVector_Node_ptr_ref_vtable =
    Matcher_vtable<*const ZoneVector<*mut Node>, Matcher_ZoneVector_Node_ptr_ref>;

pub type Matcher_BasicBlock_ref_vtable = Matcher_vtable<*const BasicBlock, Matcher<*const BasicBlock, BasicBlock>>;

pub type Matcher_const_CallDescriptor_ptr_vtable =
    Matcher_vtable<*const CallDescriptor, Matcher<*const CallDescriptor, *const CallDescriptor>>;

pub type Matcher_Inputs_ref_vtable = Matcher_vtable<*const Node_Inputs, Matcher<*const Node_Inputs, Node_Inputs>>;

pub type Matcher_Uses_ref_vtable = Matcher_vtable<*const Node_Uses, Matcher<*const Node_Uses, Node_Uses>>;

pub type Matcher_BitMask_u32_16_ref_vtable =
    Matcher_vtable<*const BitMask_u32_16, Matcher<*const BitMask_u32_16, BitMask_u32_16>>;

pub type Matcher_BitMask_usize_8_3_ref_vtable =
    Matcher_vtable<*const BitMask_usize_8_3, Matcher<*const BitMask_usize_8_3, BitMask_usize_8_3>>;

pub type Matcher_Status_ref_vtable = Matcher_vtable<*const Status, Matcher<*const Status, Status>>;

pub type Matcher_EmbedderStackState_vtable =
    Matcher_vtable<EmbedderStackState, Matcher<EmbedderStackState, EmbedderStackState>>;

pub type Matcher_GCConfig_vtable = Matcher_vtable<GCConfig, Matcher<GCConfig, GCConfig>>;

pub type Matcher_f64_vtable = Matcher_vtable<f64, Matcher<f64, f64>>;

pub type Matcher_f32_vtable = Matcher_vtable<f32, Matcher<f32, f32>>;

pub type Matcher_isize_vtable = Matcher_vtable<isize, Matcher<isize, isize>>;

pub type Matcher_unique_ptr_IdleTask_vtable =
    Matcher_vtable<unique_ptr_IdleTask, Matcher<unique_ptr_IdleTask, unique_ptr_IdleTask>>;

pub type Matcher_unique_ptr_Task_vtable =
    Matcher_vtable<__Cr_unique_ptr_Task_abff1, Matcher<__Cr_unique_ptr_Task_abff1, __Cr_unique_ptr_Task_abff1>>;

pub type Matcher_u32_vtable = Matcher_vtable<u32, Matcher<u32, u32>>;

pub type Matcher_usize_vtable = Matcher_vtable<usize, Matcher<usize, usize>>;

pub type Matcher_Isolate_ptr_vtable = Matcher_vtable<*mut Isolate, Matcher<*mut Isolate, *mut Isolate>>;

pub type Matcher_Local_Object =
    Matcher<Local<crate::include::v8_object::Object>, Local<crate::include::v8_object::Object>>;

pub type Matcher_Local_Object_vtable = Matcher_vtable<Local<crate::include::v8_object::Object>, Matcher_Local_Object>;

pub type Matcher_Local_SharedArrayBuffer = Matcher<Local<SharedArrayBuffer>, Local<SharedArrayBuffer>>;

pub type Matcher_Local_SharedArrayBuffer_vtable =
    Matcher_vtable<Local<SharedArrayBuffer>, Matcher_Local_SharedArrayBuffer>;

pub type Matcher_FunctionRef_fn = Matcher<FunctionRef<unsafe fn(usize) -> bool>, FunctionRef<unsafe fn(usize) -> bool>>;

pub type Matcher_FunctionRef_fn_vtable = Matcher_vtable<FunctionRef<unsafe fn(usize) -> bool>, Matcher_FunctionRef_fn>;

pub type Matcher_ExternalReference_vtable =
    Matcher_vtable<ExternalReference, Matcher<ExternalReference, ExternalReference>>;

pub type Matcher_Handle_HeapObject = Matcher<Handle<HeapObject>, Handle<HeapObject>>;

pub type Matcher_Handle_HeapObject_vtable = Matcher_vtable<Handle<HeapObject>, Matcher_Handle_HeapObject>;

pub type Matcher_MachineRepresentation_vtable =
    Matcher_vtable<MachineRepresentation, Matcher<MachineRepresentation, MachineRepresentation>>;

pub type Matcher_MachineType_vtable = Matcher_vtable<MachineType, Matcher<MachineType, MachineType>>;

pub type Matcher_BasicBlock_ptr_ref_vtable =
    Matcher_vtable<*const *mut BasicBlock, Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

pub type Matcher_ContextAccess_vtable = Matcher_vtable<ContextAccess, Matcher<ContextAccess, ContextAccess>>;

pub type Matcher_ElementAccess_vtable = Matcher_vtable<ElementAccess, Matcher<ElementAccess, ElementAccess>>;

pub type Matcher_FieldAccess_vtable = Matcher_vtable<FieldAccess, Matcher<FieldAccess, FieldAccess>>;

pub type Matcher_IfValueParameters_vtable =
    Matcher_vtable<IfValueParameters, Matcher<IfValueParameters, IfValueParameters>>;

pub type Matcher_Node_ptr_vtable = Matcher_vtable<*mut Node, Matcher<*mut Node, *mut Node>>;

pub type Matcher_Node_ptr_ref_vtable = Matcher_vtable<*const *mut Node, Matcher<*const *mut Node, *mut Node>>;

pub type Matcher_ObjectAccess_vtable = Matcher_vtable<ObjectAccess, Matcher<ObjectAccess, ObjectAccess>>;

pub type Matcher_StackSlotRepresentation_vtable =
    Matcher_vtable<StackSlotRepresentation, Matcher<StackSlotRepresentation, StackSlotRepresentation>>;

pub type Matcher_StoreRepresentation_vtable =
    Matcher_vtable<StoreRepresentation, Matcher<StoreRepresentation, StoreRepresentation>>;

pub type Matcher_Status_vtable = Matcher_vtable<Status, Matcher<Status, Status>>;

/// The following two specializations allow the user to write str
/// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string
/// matcher is expected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_ref {
    pub base: MatcherBase<*const string, string>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_ref_vtable {
    pub destroy: unsafe fn(*mut Matcher_string_ref),
    pub delete: unsafe fn(*mut Matcher_string_ref),
    pub DescribeTo: unsafe fn(*const Matcher_string_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const Matcher_string_ref, *mut ostream),
}

impl rt::Destroy for Matcher_string_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_string_ref) { Matcher_string_ref::dtor(this) }
}

pub static Matcher_string_ref_VTABLE: rt::Const<(rt::VTable<Matcher_string_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_string_ref_vtable {
            destroy: Matcher_string_ref::dtor,
            delete: |p0| unsafe {
                Matcher_string_ref::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase::<*const string, string>::internal_DescribeTo_ostream_ptr_const_16874(
                    p0 as *const MatcherBase<*const string, string>,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase::<*const string, string>::internal_DescribeNegationTo_ostream_ptr_const_62e5b(
                    p0 as *const MatcherBase<*const string, string>,
                    p1,
                )
            },
        },
    },));

impl Matcher_string_ref {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn testing_new_Matcher_string_ref_ref_7dc6c(p1: *const Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const string, string>::internal_new_MatcherBase_string_ref_ref_c4f4f(
                p1 as *const MatcherBase<*const string, string>,
            ),
        };
        this.base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn testing_new_Matcher_string_ref_ref_f8801(p1: *mut Self) -> Self {
        let mut this = Self {
            base: MatcherBase::<*const string, string>::internal_new_MatcherBase_string_ref_ref_fccf0(
                p1 as *mut MatcherBase<*const string, string>,
            ),
        };
        this.base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase::<*const string, string>::op_assign(
            this as *mut MatcherBase<*const string, string>,
            p1 as *mut MatcherBase<*const string, string>,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherBase::<*const string, string>::internal_dtor_8e82e(this as *mut MatcherBase<*const string, string>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn ctor_MatcherInterface_string_ref_ptr(this: *mut Self, impl_: *const MatcherInterface<*const string>) {
        MatcherBase::<*const string, string>::ctor_string_ref(this as *mut MatcherBase<*const string, string>, impl_);
        (*this).base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher<string>) {
        MatcherBase::<*const string, string>::internal_ctor_EqMatcher_string_void_EqMatcher_string_ref_276_6c44d(
            this as *mut MatcherBase<*const string, string>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_string_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string {
    pub base: MatcherBase<string, string>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_vtable {
    pub destroy: unsafe fn(*mut Matcher_string),
    pub delete: unsafe fn(*mut Matcher_string),
    pub DescribeTo: unsafe fn(*const Matcher_string, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const Matcher_string, *mut ostream),
}

impl rt::Destroy for Matcher_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_string) { Matcher_string::dtor(this) }
}

pub static Matcher_string_VTABLE: rt::Const<(rt::VTable<Matcher_string_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: Matcher_string_vtable {
        destroy: Matcher_string::dtor,
        delete: |p0| unsafe {
            Matcher_string::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        DescribeTo: |p0, p1| unsafe {
            MatcherBase::<string, string>::internal_DescribeTo_ostream_ptr_const_335a0(
                p0 as *const MatcherBase<string, string>,
                p1,
            )
        },
        DescribeNegationTo: |p0, p1| unsafe {
            MatcherBase::<string, string>::internal_DescribeNegationTo_ostream_ptr_const_07895(
                p0 as *const MatcherBase<string, string>,
                p1,
            )
        },
    },
},));

impl Matcher_string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase::<string, string>::op_assign(
            this as *mut MatcherBase<string, string>,
            p1 as *mut MatcherBase<string, string>,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherBase::<string, string>::internal_dtor_ce832(this as *mut MatcherBase<string, string>);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher<string>) {
        MatcherBase::<string, string>::internal_ctor_EqMatcher_string_void_EqMatcher_string_ref_276_dc088(
            this as *mut MatcherBase<string, string>,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_string_VTABLE.0.0.slots as *const rt::Table;
    }
}

/// The following two specializations allow the user to write str
/// instead of Eq(str) and "foo" instead of Eq("foo") when a std::string_view
/// matcher is expected.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_view_ref {
    pub base: MatcherBase_string_view_ref,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_view_ref_vtable {
    pub destroy: unsafe fn(*mut Matcher_string_view_ref),
    pub delete: unsafe fn(*mut Matcher_string_view_ref),
    pub DescribeTo: unsafe fn(*const Matcher_string_view_ref, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const Matcher_string_view_ref, *mut ostream),
}

impl rt::Destroy for Matcher_string_view_ref {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_string_view_ref) { Matcher_string_view_ref::dtor(this) }
}

pub static Matcher_string_view_ref_VTABLE: rt::Const<(rt::VTable<Matcher_string_view_ref_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_string_view_ref_vtable {
            destroy: Matcher_string_view_ref::dtor,
            delete: |p0| unsafe {
                Matcher_string_view_ref::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_string_view_ref::internal_DescribeTo_ostream_ptr_const_969e9(
                    p0 as *const MatcherBase_string_view_ref,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_string_view_ref::internal_DescribeNegationTo_ostream_ptr_const_42d8a(
                    p0 as *const MatcherBase_string_view_ref,
                    p1,
                )
            },
        },
    },));

impl Matcher_string_view_ref {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase_string_view_ref::op_assign(
            this as *mut MatcherBase_string_view_ref,
            p1 as *mut MatcherBase_string_view_ref,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherBase_string_view_ref::internal_dtor_27d38(this as *mut MatcherBase_string_view_ref);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher<string>) {
        MatcherBase_string_view_ref::internal_ctor_EqMatcher_string_void_EqMatcher_string_ref_276_c3287(
            this as *mut MatcherBase_string_view_ref,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_string_view_ref_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_view {
    pub base: MatcherBase_string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Matcher_string_view_vtable {
    pub destroy: unsafe fn(*mut Matcher_string_view),
    pub delete: unsafe fn(*mut Matcher_string_view),
    pub DescribeTo: unsafe fn(*const Matcher_string_view, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const Matcher_string_view, *mut ostream),
}

impl rt::Destroy for Matcher_string_view {
    #[inline(always)]
    unsafe fn destroy(this: *mut Matcher_string_view) { Matcher_string_view::dtor(this) }
}

pub static Matcher_string_view_VTABLE: rt::Const<(rt::VTable<Matcher_string_view_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Matcher_string_view_vtable {
            destroy: Matcher_string_view::dtor,
            delete: |p0| unsafe {
                Matcher_string_view::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            DescribeTo: |p0, p1| unsafe {
                MatcherBase_string_view::internal_DescribeTo_ostream_ptr_const_d6a06(
                    p0 as *const MatcherBase_string_view,
                    p1,
                )
            },
            DescribeNegationTo: |p0, p1| unsafe {
                MatcherBase_string_view::internal_DescribeNegationTo_ostream_ptr_const_3de33(
                    p0 as *const MatcherBase_string_view,
                    p1,
                )
            },
        },
    },));

impl Matcher_string_view {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        MatcherBase_string_view::op_assign(this as *mut MatcherBase_string_view, p1 as *mut MatcherBase_string_view);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        MatcherBase_string_view::internal_dtor_1a56d(this as *mut MatcherBase_string_view);
    }

    #[inline]
    pub unsafe fn ctor_EqMatcher_string_void(this: *mut Self, m: *mut EqMatcher<string>) {
        MatcherBase_string_view::internal_ctor_EqMatcher_string_void_EqMatcher_string_ref_276_304bf(
            this as *mut MatcherBase_string_view,
            m,
        );
        (*this).base.base.vptr = &raw const Matcher_string_view_VTABLE.0.0.slots as *const rt::Table;
    }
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
    pub unsafe fn new(an_impl: Impl) -> Self { Self { impl_: an_impl } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcher_MonomorphicImpl<Impl, T> {
    pub base: MatcherInterface<T>,
    pub impl_: Impl,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PolymorphicMatcher_MonomorphicImpl_vtable<Impl, T> {
    pub destroy: unsafe fn(*mut PolymorphicMatcher_MonomorphicImpl<Impl, T>),
    pub delete: unsafe fn(*mut PolymorphicMatcher_MonomorphicImpl<Impl, T>),
    pub DescribeTo: unsafe fn(*const PolymorphicMatcher_MonomorphicImpl<Impl, T>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const PolymorphicMatcher_MonomorphicImpl<Impl, T>, *mut ostream),
    pub MatchAndExplain:
        unsafe fn(*const PolymorphicMatcher_MonomorphicImpl<Impl, T>, T, *mut MatchResultListener) -> bool,
}

/// Creates a polymorphic matcher from its implementation.  This is
/// easier to use than the PolymorphicMatcher<Impl> constructor as it
/// doesn't require you to explicitly write the template argument, e.g.
///
///   MakePolymorphicMatcher(foo);
/// vs
///   PolymorphicMatcher<TypeOfFoo>(foo);
#[inline]
pub unsafe fn MakePolymorphicMatcher<Impl: Copy>(impl_: Impl) -> PolymorphicMatcher<Impl> {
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
    pub rhs_: Rhs,
}

pub type ComparisonBase_57a1 = ComparisonBase<pair<u32, i32>>;

impl ComparisonBase<string> {
    #[inline]
    pub unsafe fn internal_ctor_ComparisonBase_EqMatcher_string_string_equal_to_90def(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).rhs_, &raw mut (*p1).rhs_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).rhs_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, rhs: *const string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).rhs_, rhs);
    }

    #[inline]
    pub unsafe fn internal_MatchAndExplain_string_string_ref_ostream_ptr_const_698_afd8c(
        this: *const Self,
        lhs: *const string,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_string_ref_string_ref(lhs, &raw const (*this).rhs_)
    }

    #[inline]
    pub unsafe fn MatchAndExplain_string_view(
        this: *const Self,
        lhs: basic_string_view<i8, char_traits_i8>,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_string_view_ref_string_ref(lhs, &raw const (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_de7a7(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<string>::Desc()), c" ".as_ptr());
        UniversalPrint_string(&raw const (*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_14870(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<string>::NegatedDesc()),
            c" ".as_ptr(),
        );
        UniversalPrint_string(&raw const (*this).rhs_, os);
    }
}

impl<Rhs: Copy> ComparisonBase<Rhs> {
    #[inline]
    pub unsafe fn new(rhs: Rhs) -> Self { Self { rhs_: rhs } }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_11c39(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<Rhs>::Desc()), c" ".as_ptr());
        internal_UniversalPrint_T_ostream_ptr_1190_6190b::<Rhs>(&raw const (*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_86a99(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<Rhs>::NegatedDesc()), c" ".as_ptr());
        internal_UniversalPrint_T_ostream_ptr_1190_6190b::<Rhs>(&raw const (*this).rhs_, os);
    }
}

impl ComparisonBase<i32> {
    #[inline]
    pub unsafe fn internal_MatchAndExplain_T_ostream_ptr_const_698_85e1f(
        this: *const Self,
        lhs: i32,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).__Cr_call_T_T_const_311_a2ee9(lhs, (*this).rhs_)
    }
}

impl ComparisonBase<u8> {
    #[inline]
    pub unsafe fn internal_MatchAndExplain_T_ostream_ptr_const_698_ee0df(
        this: *const Self,
        lhs: u8,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).__Cr_call_T_T_const_311_90f7f(lhs, (*this).rhs_)
    }
}

impl<T: Copy> ComparisonBase<*mut T> {
    #[inline]
    pub unsafe fn internal_MatchAndExplain_T_ostream_ptr_const_698_d54c7(
        this: *const Self,
        lhs: *mut T,
        p2: *mut ostream,
    ) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).__Cr_call_T_T_const_311_3534f::<T>(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_8dea3(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<*mut T>::Desc()), c" ".as_ptr());
        internal_UniversalPrint_T_ostream_ptr_1190_3fe17::<T>((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_b0911(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<*mut T>::NegatedDesc()),
            c" ".as_ptr(),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_3fe17::<T>((*this).rhs_, os);
    }
}

impl<T: Copy> ComparisonBase<TNode<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn MatchAndExplain_Node_ptr_ref(this: *const Self, lhs: *mut Node, p2: *mut ostream) -> bool {
        rt::zeroed!(__Cr_equal_to_ba65a).call_Node_ptr_ref::<T>(lhs, (*this).rhs_)
    }

    #[inline]
    pub unsafe fn internal_DescribeTo_ostream_ptr_const_8357f(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<TNode<T>>::Desc()), c" ".as_ptr());
        internal_UniversalPrint_T_ostream_ptr_1190_793d5::<T>((*this).rhs_, os);
    }

    #[inline]
    pub unsafe fn internal_DescribeNegationTo_ostream_ptr_const_077b3(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(os, EqMatcher::<TNode<T>>::NegatedDesc()),
            c" ".as_ptr(),
        );
        internal_UniversalPrint_T_ostream_ptr_1190_793d5::<T>((*this).rhs_, os);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EqMatcher<Rhs> {
    pub base: ComparisonBase<Rhs>,
}

pub type EqMatcher_pair_const_UseCounterFeature_i32 = EqMatcher<pair<u32, i32>>;

impl rt::Destroy for EqMatcher<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut EqMatcher<string>) { EqMatcher::<string>::dtor(this) }
}

impl EqMatcher<string> {
    #[inline]
    pub unsafe fn internal_ctor_EqMatcher_string_ref_610a6(this: *mut Self, p1: *mut Self) {
        ComparisonBase::<string>::internal_ctor_ComparisonBase_EqMatcher_string_string_equal_to_90def(
            this as *mut ComparisonBase<string>,
            p1 as *mut ComparisonBase<string>,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ComparisonBase::<string>::dtor(this as *mut ComparisonBase<string>); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, rhs: *const string) {
        ComparisonBase::<string>::ctor(this as *mut ComparisonBase<string>, rhs);
    }
}

impl<Rhs: Copy> EqMatcher<Rhs> {
    #[inline]
    pub unsafe fn new(rhs: Rhs) -> Self { Self { base: ComparisonBase::<Rhs>::new(rhs) } }

    #[inline]
    pub unsafe fn Desc() -> *const i8 { c"is equal to".as_ptr() }

    #[inline]
    pub unsafe fn NegatedDesc() -> *const i8 { c"isn't equal to".as_ptr() }
}

/// Implements polymorphic matchers MatchesRegex(regex) and
/// ContainsRegex(regex), which can be used as a Matcher<T> as long as
/// T can be converted to a string.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchesRegexMatcher {
    pub regex_: shared_ptr<RE, *const RE>,
    pub full_match_: bool,
}

#[cfg(feature = "unittests")]
impl rt::Destroy for MatchesRegexMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatchesRegexMatcher) { MatchesRegexMatcher::dtor(this) }
}

#[cfg(feature = "unittests")]
impl MatchesRegexMatcher {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { regex_: shared_ptr::<RE, *const RE>::__Cr_new_T_d58d3((*p1).regex_), full_match_: (*p1).full_match_ }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr::<RE, *const RE>::dtor(&raw mut (*this).regex_); }

    #[inline]
    pub unsafe fn new_RE_ptr(regex: *const RE, full_match: bool) -> Self {
        Self { regex_: shared_ptr::<RE, *const RE>::new_const_RE_0(regex), full_match_: full_match }
    }

    #[inline]
    pub unsafe fn DescribeTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                os,
                if (*this).full_match_ { c"matches".as_ptr() } else { c"contains".as_ptr() },
            ),
            c" regular expression ".as_ptr(),
        );
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), RE::pattern((*this).regex_.op_arrow()), rt::zeroed!(allocator<i8>));
            internal_UniversalPrinter_13655::Print_string_ref(t_1.live(), os);
        }
    }

    #[inline]
    pub unsafe fn DescribeNegationTo(this: *const Self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(os, c"doesn't ".as_ptr()),
                if (*this).full_match_ { c"match".as_ptr() } else { c"contain".as_ptr() },
            ),
            c" regular expression ".as_ptr(),
        );
        {
            rt::temp!(t_1, string);
            string::ctor_0(t_1.p(), RE::pattern((*this).regex_.op_arrow()), rt::zeroed!(allocator<i8>));
            internal_UniversalPrinter_13655::Print_string_ref(t_1.live(), os);
        }
    }
}

/// Matches a string that contains regular expression 'regex'.
/// The matcher takes ownership of 'regex'.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn ContainsRegex(regex: *const RE) -> PolymorphicMatcher<MatchesRegexMatcher> {
    MakePolymorphicMatcher_MatchesRegexMatcher(&rt::scoped(MatchesRegexMatcher::new_RE_ptr(regex, false)).0)
}

/// Creates a polymorphic matcher that matches anything equal to x.
/// Note: if the parameter of Eq() were declared as const T&, Eq("foo")
/// wouldn't compile.
#[inline]
pub unsafe fn Eq<T: Copy>(x: T) -> EqMatcher<T> { EqMatcher::<T>::new(x) }

#[inline]
pub unsafe fn Eq_string(ret: *mut EqMatcher<string>, x: *mut string) { EqMatcher::<string>::ctor(ret, x); }
