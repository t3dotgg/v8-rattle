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
// From third_party/googletest/src/googlemock/include/gmock/gmock-matchers.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_object;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_platform::Task;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, back_inserter, eq_wrap_iter};
use crate::lib::map::{MapConstIteratorI32UseCounterFeature, MapI32UseCounterFeature, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::stringstream;
use crate::lib::string::{eq, string};
use crate::lib::tuple::{
    TupleIsolateLocal, TupleIsolateMatcherObject, TupleIsolateMatcherSharedArrayBuffer, TupleMatcher,
    TupleMatcherMatcher, TupleNode, TupleNodeMatcherNode, TupleNodeMatcherU32, TupleStringEndsWithMatcher, TupleTask,
    TupleTaskMatcherF64, get_copy_0_2, get_copy_0_3, get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_2, get_copy_1_3,
    get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2, get_copy_2_2, get_copy_2_3, get_copy_2_4, get_copy_2_5,
    get_copy_3_tuple, get_copy_4_tuple, get_copy_local_1, get_copy_matcher_0, get_copy_matcher_1,
    get_copy_matcher_tuple, get_copy_ptr_0, get_copy_ptr_1, get_copy_tuple_4, get_copy_tuple_5,
    make_tuple_with_2_args_3, make_tuple_with_3_args_2, make_tuple_with_4_args_2, make_tuple_with_arg_2, tuple,
    tuple_0, tuple_1, tuple_1_3, tuple_2, tuple_4,
};
use crate::lib::type_traits::{false_type, integral_constant};
use crate::lib::utility::{integer_sequence_1, pair};
use crate::lib::vector::{
    VectorBasicBlock, VectorI32Matcher, VectorNodeMatcher, VectorNodeMatcher_2, VectorTryAbortResult, VectorU16Matcher,
    VectorU32Matcher, VectorU8Matcher, VectorUseCounterFeature, vector,
};
use crate::src::base::vector::Vector;
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT};
use crate::src::compiler::node::{Node, NodeInputs, NodeUses, UsesConstIterator};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::copies::lib::tuple::{TupleI32I32, make_tuple};
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::BitMask;
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::universal_print_string;
use crate::test_::unittests::copies::lib::tuple::{
    TupleF32, TupleF64, TupleGCConfig, TupleIsolateU32, TupleStringHasSubstrMatcher, get_copy_f32, get_copy_f64_tuple,
    get_copy_gc_config, get_copy_i32_i32_0, get_copy_i32_i32_1, get_copy_u32_1, make_tuple_node, make_tuple_ptrrtcvoid,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::StlContainerView;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatcherI32Span, MatcherI32Vector,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    print_to_string_string, print_to_string_u8, universal_print_i8_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::NativeArray;
use crate::testing::gmock_support::{BitEqMatcherP, BitEqMatcherPGmockImpl};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnyOfMatcherImpl, AnyOfMatcherImplVtable, CastAndAppendTransform, ContainsMatcherImpl, ContainsMatcherImplVtable,
    ElementsAreArrayMatcher, ElementsAreMatcher, ElementsAreMatcherI32, ElementsAreMatcherImpl,
    ElementsAreMatcherImplString, ElementsAreMatcherImplU16, ElementsAreMatcherImplU32, ElementsAreMatcherImplU8,
    ElementsAreMatcherImplVtable, ElementsAreMatcherImplVtableI32Span, ElementsAreMatcherImplVtableI32Vector,
    ElementsAreMatcherImplVtableI32Vector_2, ElementsAreMatcherImplVtableString, ElementsAreMatcherImplVtableU16,
    ElementsAreMatcherImplVtableU32Array, ElementsAreMatcherImplVtableU32BitMask, ElementsAreMatcherImplVtableU8,
    ElementsAreMatcherImplVtableUsize, ElementsAreMatcherNode, FloatingEqMatcherImpl, FloatingEqMatcherImplVtable,
    IsNullMatcher, MatchMatrix, MatcherBaseImpl, MatcherCastImpl, MatcherCastImplImpl, MatcherCastImplImplVtable,
    MatcherCastImplMatcher, MatcherCastImplUseCounterFeature, PredicateFormatterFromMatcher,
    PredicateFormatterFromMatcherI32, QuantifierMatcherImpl, QuantifierMatcherImplVtable, StringMatchResultListener,
    TransformTupleValuesHelperI32Matcher, TransformTupleValuesHelperIterateOverTupleI32Allocator0,
    TransformTupleValuesHelperIterateOverTupleI32Allocator1, TransformTupleValuesHelperIterateOverTupleI32Allocator2,
    TransformTupleValuesHelperIterateOverTupleNodeMatcherPtrrtcvoid0,
    TransformTupleValuesHelperIterateOverTupleNodeMatcherPtrrtcvoid1,
    TransformTupleValuesHelperIterateOverTupleNodePtr0Vector, TransformTupleValuesHelperIterateOverTupleNodePtr1Vector,
    TransformTupleValuesHelperIterateOverTupleNodePtr2Vector, TransformTupleValuesHelperIterateOverTupleNodePtr3Vector,
    TuplePrefix, TuplePrefix0, UnorderedElementsAreMatcher, UnorderedElementsAreMatcherImpl,
    UnorderedElementsAreMatcherImplBase, UnorderedElementsAreMatcherImplVtable, UnorderedMatcherRequire,
    UnorderedMatcherRequireFlags, VariadicMatcher, VariadicMatcherAllOfMatcherImpl, case_insensitive_c_string_equals,
    elements_are_array_ptr, match_print_and_explain, match_print_and_explain_2, matcher_cast, print_if_not_empty,
    safe_matcher_cast, safe_matcher_cast_matcher, transform_tuple_values,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    DummyMatchResultListener, EqMatcher, MatchResultListener, Matcher, MatcherBaseTask, MatcherBaseUseCounterFeature,
    MatcherDescriberInterface, MatcherInterface, MatcherString, MatcherTask, MatcherUseCounterFeature,
    PolymorphicMatcher, make_matcher, make_polymorphic_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, print_to_string_2, print_to_string_5, print_to_string_ptr, universal_print, universal_print_2,
    universal_print_3, universal_print_4, universal_print_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::Double;
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
use crate::third_party::inspector_protocol::crdtp::status::Status;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl MatcherCastImpl<Ptr<f64>, i32> {
    #[inline]
    pub unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<f64>, f64>>,
        polymorphic_matcher_or_value: i32,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ret.construct_from_value(polymorphic_matcher_or_value as f64);
    }
}

impl MatcherCastImpl<Ptr<f64>, FloatingEqMatcher> {
    #[inline]
    pub unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<f64>, f64>>,
        polymorphic_matcher_or_value: Ptr<FloatingEqMatcher>,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        polymorphic_matcher_or_value.to_matcher_2(ret);
    }
}

impl MatcherCastImpl<Ptr<MapI32UseCounterFeature>, UnorderedElementsAreArrayMatcher> {
    #[inline]
    pub unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>>,
        polymorphic_matcher_or_value: Ptr<UnorderedElementsAreArrayMatcher>,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        polymorphic_matcher_or_value.to_matcher(ret);
    }
}

impl MatcherCastImpl<Ptr<u8>, i32> {
    #[inline]
    pub unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<u8>, u8>>,
        polymorphic_matcher_or_value: i32,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ret.construct_from_value(polymorphic_matcher_or_value as u8);
    }
}

impl MatcherCastImpl<Ptr<u32>, i32> {
    #[inline]
    pub unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<u32>, u32>>,
        polymorphic_matcher_or_value: i32,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ret.construct_from_value(polymorphic_matcher_or_value as u32);
    }
}

impl MatcherCastImpl<Ptr<Ptr<Node>>, Ptr<rt::c_void>> {
    #[inline]
    pub unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
        polymorphic_matcher_or_value: Ptr<Ptr<rt::c_void>>,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ret.construct_from_ptrrtcvoid(Ptr::null());
    }
}

impl MatcherCastImplImpl<Ptr<TNode<Context>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<TNode<Context>>>::new_context(),
            source_matcher: <Matcher<Ptr<Node>>>::new_copy(source_matcher),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_CONTEXT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_CONTEXT_VTABLE));
        self.source_matcher.destroy();
        MatcherInterface::<Ptr<TNode<Context>>>::destroy(self);
    }
}

impl MatcherCastImplImpl<Ptr<TNode<Int32T>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<TNode<Int32T>>>::new_int32_t(),
            source_matcher: <Matcher<Ptr<Node>>>::new_copy(source_matcher),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_INT32_T_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_INT32_T_VTABLE));
        self.source_matcher.destroy();
        MatcherInterface::<Ptr<TNode<Int32T>>>::destroy(self);
    }
}

impl MatcherCastImplImpl<Ptr<TNode<IntPtrT>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<TNode<IntPtrT>>>::new_int_ptr_t(),
            source_matcher: <Matcher<Ptr<Node>>>::new_copy(source_matcher),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_INT_PTR_T_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_INT_PTR_T_VTABLE));
        self.source_matcher.destroy();
        MatcherInterface::<Ptr<TNode<IntPtrT>>>::destroy(self);
    }
}

impl MatcherCastImplImpl<Ptr<TNode<Object>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<TNode<Object>>>::new_object(),
            source_matcher: <Matcher<Ptr<Node>>>::new_copy(source_matcher),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_OBJECT_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_OBJECT_VTABLE));
        self.source_matcher.destroy();
        MatcherInterface::<Ptr<TNode<Object>>>::destroy(self);
    }
}

impl MatcherCastImplImpl<Ptr<TNode<Smi>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<TNode<Smi>>>::new_smi(),
            source_matcher: <Matcher<Ptr<Node>>>::new_copy(source_matcher),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_SMI_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_SMI_VTABLE));
        self.source_matcher.destroy();
        MatcherInterface::<Ptr<TNode<Smi>>>::destroy(self);
    }
}

impl MatcherCastImplImpl<Ptr<TNode<Uint32T>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<TNode<Uint32T>>>::new_uint32_t(),
            source_matcher: <Matcher<Ptr<Node>>>::new_copy(source_matcher),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_UINT32_T_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_UINT32_T_VTABLE));
        self.source_matcher.destroy();
        MatcherInterface::<Ptr<TNode<Uint32T>>>::destroy(self);
    }
}

impl MatcherCastImplImpl<Ptr<TNode<UintPtrT>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<TNode<UintPtrT>>>::new_uint_ptr_t(),
            source_matcher: <Matcher<Ptr<Node>>>::new_copy(source_matcher),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_UINT_PTR_T_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_UINT_PTR_T_VTABLE));
        self.source_matcher.destroy();
        MatcherInterface::<Ptr<TNode<UintPtrT>>>::destroy(self);
    }
}

impl MatcherCastImplImpl<Ptr<Status>, Matcher<Status>> {
    #[inline]
    pub unsafe fn new(source_matcher: Ptr<Matcher<Status>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<Status>>::new_status(),
            source_matcher: <Matcher<Status>>::new_copy(source_matcher),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_STATUS_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_STATUS_VTABLE));
        self.source_matcher.destroy();
        MatcherInterface::<Ptr<Status>>::destroy(self);
    }
}

impl MatcherCastImplImpl<Ptr<Ptr<Node>>, Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<Ptr<Node>>>::new_node(),
            source_matcher: <Matcher<Ptr<Node>>>::new_copy(source_matcher),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_NODE_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(MATCHER_CAST_IMPL_IMPL_NODE_VTABLE));
        self.source_matcher.destroy();
        MatcherInterface::<Ptr<Ptr<Node>>>::destroy(self);
    }
}

pub static MATCHER_CAST_IMPL_IMPL_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<Matcher<Ptr<Node>>, TNode<Context>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherCastImplImplVtable::<Matcher<Ptr<Node>>, TNode<Context>> {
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

pub static MATCHER_CAST_IMPL_IMPL_INT32_T_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<Matcher<Ptr<Node>>, TNode<Int32T>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherCastImplImplVtable::<Matcher<Ptr<Node>>, TNode<Int32T>> {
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

pub static MATCHER_CAST_IMPL_IMPL_INT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<Matcher<Ptr<Node>>, TNode<IntPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherCastImplImplVtable::<Matcher<Ptr<Node>>, TNode<IntPtrT>> {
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

pub static MATCHER_CAST_IMPL_IMPL_OBJECT_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<Matcher<Ptr<Node>>, TNode<Object>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherCastImplImplVtable::<Matcher<Ptr<Node>>, TNode<Object>> {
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

pub static MATCHER_CAST_IMPL_IMPL_SMI_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<Matcher<Ptr<Node>>, TNode<Smi>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherCastImplImplVtable::<Matcher<Ptr<Node>>, TNode<Smi>> {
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

pub static MATCHER_CAST_IMPL_IMPL_UINT32_T_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<Matcher<Ptr<Node>>, TNode<Uint32T>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherCastImplImplVtable::<Matcher<Ptr<Node>>, TNode<Uint32T>> {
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

pub static MATCHER_CAST_IMPL_IMPL_UINT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<Matcher<Ptr<Node>>, TNode<UintPtrT>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherCastImplImplVtable::<Matcher<Ptr<Node>>, TNode<UintPtrT>> {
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

pub static MATCHER_CAST_IMPL_IMPL_STATUS_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<Matcher<Status>, Status>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherCastImplImplVtable::<Matcher<Status>, Status> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain_2(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static MATCHER_CAST_IMPL_IMPL_NODE_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<Matcher<Ptr<Node>>, Ptr<Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MatcherCastImplImplVtable::<Matcher<Ptr<Node>>, Ptr<Node>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain_2(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

impl MatcherCastImplMatcher<Ptr<i32>, Matcher<Ptr<i32>, i32>> {
    #[inline]
    pub unsafe fn cast_i32(ret: Ptr<Matcher<Ptr<i32>, i32>>, matcher: Ptr<Matcher<Ptr<i32>, i32>>) {
        *ret.m() = Matcher::<Ptr<i32>, i32>::new_copy(matcher);
    }
}

impl MatcherCastImplMatcher<Ptr<u8>, Matcher<Ptr<u8>, u8>> {
    #[inline]
    pub unsafe fn cast_u8(ret: Ptr<Matcher<Ptr<u8>, u8>>, matcher: Ptr<Matcher<Ptr<u8>, u8>>) {
        *ret.m() = Matcher::<Ptr<u8>, u8>::new_copy(matcher);
    }
}

impl MatcherCastImplMatcher<Ptr<u32>, Matcher<Ptr<u32>, u32>> {
    #[inline]
    pub unsafe fn cast_u32(ret: Ptr<Matcher<Ptr<u32>, u32>>, matcher: Ptr<Matcher<Ptr<u32>, u32>>) {
        *ret.m() = Matcher::<Ptr<u32>, u32>::new_copy(matcher);
    }
}

impl MatcherBaseImpl<BitEqMatcherP<f32>, TupleF32> {
    #[inline]
    pub unsafe fn apply(&self, ret: Ptr<Matcher<f32>>, p1: integer_sequence_1) {
        ret.construct(
            rt::new_at(
                rt::operator_new(size_of::<BitEqMatcherPGmockImpl<f32, f32>>())
                    .cast::<BitEqMatcherPGmockImpl<f32, f32>>(),
                BitEqMatcherPGmockImpl::<f32, f32>::new(*get_copy_f32(self.params.p())),
            )
            .cast(),
        );
    }
}

/// Matches the value against the given matcher, prints the value and explains
/// the match result to the listener. Returns the match result.
/// 'listener' must not be NULL.
/// Value cannot be passed by const reference, because some matchers take a
/// non-const argument.
pub unsafe fn match_print_and_explain_i8(
    value: Ptr<Ptr<i8>>,
    matcher: Ptr<Matcher<Ptr<Ptr<i8>>, Ptr<i8>>>,
    listener: Ptr<MatchResultListener>,
) -> bool {
    if !listener.is_interested() {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return matcher.matches(value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = matcher.match_and_explain(value, inner_listener.cast());
    universal_print_i8_ptr(*value, listener.stream());
    {
        rt::object!(string, t = inner_listener.str());
        print_if_not_empty(t, listener.stream());
    }
    match_
}

pub unsafe fn match_print_and_explain_string(
    value: Ptr<string>,
    matcher: Ptr<MatcherString>,
    listener: Ptr<MatchResultListener>,
) -> bool {
    if !listener.is_interested() {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return matcher.matches(value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = matcher.match_and_explain(value, inner_listener.cast());
    universal_print_string(value, listener.stream());
    {
        rt::object!(string, t = inner_listener.str());
        print_if_not_empty(t, listener.stream());
    }
    match_
}

pub unsafe fn match_print_and_explain_task(
    value: Ptr<unique_ptr<Task, default_delete<Task>>>,
    matcher: Ptr<MatcherTask>,
    listener: Ptr<MatchResultListener>,
) -> bool {
    if !listener.is_interested() {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBaseTask::matches(&*matcher, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBaseTask::match_and_explain(&*matcher, value, inner_listener.cast());
    universal_print_4(value, listener.stream());
    {
        rt::object!(string, t = inner_listener.str());
        print_if_not_empty(t, listener.stream());
    }
    match_
}

pub unsafe fn match_print_and_explain_node(
    value: Ptr<Ptr<Node>>,
    matcher: Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
    listener: Ptr<MatchResultListener>,
) -> bool {
    if !listener.is_interested() {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return matcher.matches(value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = matcher.match_and_explain(value, inner_listener.cast());
    universal_print_ptr(*value, listener.stream());
    {
        rt::object!(string, t = inner_listener.str());
        print_if_not_empty(t, listener.stream());
    }
    match_
}

impl TuplePrefix<1> {
    /// TuplePrefix<N>::Matches(matcher_tuple, value_tuple) returns true
    /// if and only if the first N fields of matcher_tuple matches
    /// the first N fields of value_tuple, respectively.
    #[inline]
    pub unsafe fn matches_1_f64(matcher_tuple: Ptr<TupleMatcher<Matcher<f64>>>, value_tuple: Ptr<TupleF64>) -> bool {
        TuplePrefix0::matches(matcher_tuple, value_tuple)
            && get_copy_matcher_tuple(matcher_tuple).matches(get_copy_f64_tuple(value_tuple))
    }

    #[inline]
    pub unsafe fn matches_1_node(
        matcher_tuple: Ptr<TupleNodeMatcherNode>,
        value_tuple: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    ) -> bool {
        TuplePrefix0::matches(matcher_tuple, value_tuple)
            && get_copy_0_3(matcher_tuple).matches(get_copy_0_2(value_tuple))
    }

    #[inline]
    pub unsafe fn matches_1_node_2(
        matcher_tuple: Ptr<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>,
        value_tuple: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>,
    ) -> bool {
        TuplePrefix0::matches(matcher_tuple, value_tuple)
            && get_copy_matcher_0(matcher_tuple).matches(get_copy_ptr_0(value_tuple))
    }

    /// TuplePrefix<N>::ExplainMatchFailuresTo(matchers, values, os)
    /// describes failures in matching the first N fields of matchers
    /// against the first N fields of values.  If there is no failure,
    /// nothing will be streamed to os.
    #[inline]
    pub unsafe fn explain_match_failures_to_gc_config(
        matchers: Ptr<TupleMatcher<Matcher<GCConfig>>>,
        values: Ptr<TupleGCConfig>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<GCConfig>, matcher = <Matcher<GCConfig>>::new_copy(get_copy_matcher_tuple(matchers)));
        let value = get_copy_gc_config(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_matcher_tuple(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_3(value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_f64(
        matchers: Ptr<TupleMatcher<Matcher<f64>>>,
        values: Ptr<TupleF64>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<f64>, matcher = <Matcher<f64>>::new_copy(get_copy_matcher_tuple(matchers)));
        let value = get_copy_f64_tuple(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_matcher_tuple(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print::<_, UniversalPrinter>(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_task(
        matchers: Ptr<TupleTaskMatcherF64>,
        values: Ptr<TupleTask>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<unique_ptr<Task, default_delete<Task>>>,
            matcher = <Matcher<unique_ptr<Task, default_delete<Task>>>>::new_copy(get_copy_0_tuple_2(matchers))
        );
        let value = get_copy_0_tuple(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_0_tuple_2(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_4(value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_usize(
        matchers: Ptr<TupleMatcher<Matcher<usize>>>,
        values: Ptr<tuple_1_3>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<usize>, matcher = <Matcher<usize>>::new_copy(get_copy_matcher_tuple(matchers)));
        let value = get_copy_tuple_5(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_matcher_tuple(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_2(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_isolate_1(
        matchers: Ptr<TupleMatcher<Matcher<Ptr<Isolate>>>>,
        values: Ptr<tuple_1<Ptr<Isolate>>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<Ptr<Isolate>>,
            matcher = <Matcher<Ptr<Isolate>>>::new_copy(get_copy_matcher_tuple(matchers))
        );
        let value = get_copy_tuple_4(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_matcher_tuple(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_1(
        matchers: Ptr<TupleNodeMatcherU32>,
        values: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<Ptr<Node>>, matcher = <Matcher<Ptr<Node>>>::new_copy(get_copy_0_tuple_2(matchers)));
        let value = get_copy_0_tuple(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_0_tuple_2(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_1_2(
        matchers: Ptr<TupleNodeMatcherNode>,
        values: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<Ptr<Node>>, matcher = <Matcher<Ptr<Node>>>::new_copy(get_copy_0_3(matchers)));
        let value = get_copy_0_2(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_0_3(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_1_3(
        matchers: Ptr<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>,
        values: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<Ptr<Node>>, matcher = <Matcher<Ptr<Node>>>::new_copy(get_copy_matcher_0(matchers)));
        let value = get_copy_ptr_0(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_matcher_0(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_1_4(
        matchers: Ptr<TupleMatcher<Matcher<Ptr<Node>>>>,
        values: Ptr<tuple_1<Ptr<Node>>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<Ptr<Node>>, matcher = <Matcher<Ptr<Node>>>::new_copy(get_copy_matcher_tuple(matchers)));
        let value = get_copy_tuple_4(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_matcher_tuple(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }
}

impl TuplePrefix<2> {
    #[inline]
    pub unsafe fn matches_2(
        matcher_tuple: Ptr<TupleNodeMatcherNode>,
        value_tuple: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    ) -> bool {
        TuplePrefix::<1>::matches_1_node(matcher_tuple, value_tuple)
            && get_copy_1_3(matcher_tuple).matches(get_copy_1_2(value_tuple))
    }

    #[inline]
    pub unsafe fn matches_2_2(
        matcher_tuple: Ptr<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>,
        value_tuple: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>,
    ) -> bool {
        TuplePrefix::<1>::matches_1_node_2(matcher_tuple, value_tuple)
            && get_copy_matcher_1(matcher_tuple).matches(get_copy_ptr_1(value_tuple))
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_task(
        matchers: Ptr<TupleTaskMatcherF64>,
        values: Ptr<TupleTask>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_task(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<f64>, matcher = <Matcher<f64>>::new_copy(get_copy_1_tuple_2(matchers)));
        let value = get_copy_1_tuple(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(2 - 1), c": ".p());
            get_copy_1_tuple_2(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print::<_, UniversalPrinter>(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_isolate_2(
        matchers: Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>,
        values: Ptr<TupleIsolateU32>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<u32>, matcher = <Matcher<u32>>::new_copy(get_copy_matcher_1(matchers)));
        let value = get_copy_u32_1(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(2 - 1), c": ".p());
            get_copy_matcher_1(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_2(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_isolate_2_2(
        matchers: Ptr<TupleIsolateMatcherObject>,
        values: Ptr<TupleIsolateLocal<Local<v8_object::Object>>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<Local<v8_object::Object>>,
            matcher = <Matcher<Local<v8_object::Object>>>::new_copy(get_copy_matcher_1(matchers))
        );
        let value = get_copy_local_1(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(2 - 1), c": ".p());
            get_copy_matcher_1(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_3(value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_isolate_2_3(
        matchers: Ptr<TupleIsolateMatcherSharedArrayBuffer>,
        values: Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<Local<SharedArrayBuffer>>,
            matcher = <Matcher<Local<SharedArrayBuffer>>>::new_copy(get_copy_matcher_1(matchers))
        );
        let value = get_copy_local_1(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(2 - 1), c": ".p());
            get_copy_matcher_1(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_3(value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_2(
        matchers: Ptr<TupleNodeMatcherU32>,
        values: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_node_matcher_1(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<Ptr<Node>>, matcher = <Matcher<Ptr<Node>>>::new_copy(get_copy_1_tuple_2(matchers)));
        let value = get_copy_1_tuple(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(2 - 1), c": ".p());
            get_copy_1_tuple_2(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_2_2(
        matchers: Ptr<TupleNodeMatcherNode>,
        values: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_node_matcher_1_2(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<Ptr<Node>>, matcher = <Matcher<Ptr<Node>>>::new_copy(get_copy_1_3(matchers)));
        let value = get_copy_1_2(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(2 - 1), c": ".p());
            get_copy_1_3(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_2_3(
        matchers: Ptr<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>,
        values: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_node_matcher_1_3(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<Ptr<Node>>, matcher = <Matcher<Ptr<Node>>>::new_copy(get_copy_matcher_1(matchers)));
        let value = get_copy_ptr_1(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(2 - 1), c": ".p());
            get_copy_matcher_1(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }
}

impl TuplePrefix<3> {
    #[inline]
    pub unsafe fn matches(matcher_tuple: Ptr<TupleTaskMatcherF64>, value_tuple: Ptr<TupleTask>) -> bool {
        TuplePrefix::<2>::matches(matcher_tuple, value_tuple)
            && get_copy_2_3::<_, _, _, 48>(matcher_tuple).matches(get_copy_2_4(value_tuple))
    }

    #[inline]
    pub unsafe fn matches_3(
        matcher_tuple: Ptr<TupleNodeMatcherU32>,
        value_tuple: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>,
    ) -> bool {
        TuplePrefix::<2>::matches(matcher_tuple, value_tuple)
            && get_copy_2_3::<_, _, _, 48>(matcher_tuple).matches(get_copy_2_2(value_tuple))
    }

    #[inline]
    pub unsafe fn explain_match_failures_to(
        matchers: Ptr<TupleTaskMatcherF64>,
        values: Ptr<TupleTask>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<2>::explain_match_failures_to_task(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<Ptr<SourceLocation>, SourceLocation>,
            matcher = Matcher::<Ptr<SourceLocation>, SourceLocation>::new_copy(get_copy_2_3::<_, _, _, 48>(matchers))
        );
        let value = get_copy_2_4(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(3 - 1), c": ".p());
            get_copy_2_3::<_, _, _, 48>(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print::<_, UniversalPrinter>(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_3(
        matchers: Ptr<TupleNodeMatcherU32>,
        values: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>,
        os: Ptr<ostream>,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<2>::explain_match_failures_to_node_matcher_2(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<u32>, matcher = <Matcher<u32>>::new_copy(get_copy_2_3::<_, _, _, 48>(matchers)));
        let value = get_copy_2_2(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(3 - 1), c": ".p());
            get_copy_2_3::<_, _, _, 48>(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_2(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }
}

impl TransformTupleValuesHelperIterateOverTupleI32Allocator1 {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<i32>>,
        t: Ptr<TupleI32I32>,
        out: back_insert_iterator<VectorI32Matcher>,
    ) -> back_insert_iterator<VectorI32Matcher> {
        {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t_2 = f.call::<i32, Matcher<Ptr<i32>, i32>, i32>(*get_copy_i32_i32_1(t))
            );
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleI32Allocator0).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleI32Allocator2 {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<i32>>,
        t: Ptr<TupleI32I32>,
        out: back_insert_iterator<VectorI32Matcher>,
    ) -> back_insert_iterator<VectorI32Matcher> {
        {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t_2 = f.call::<i32, Matcher<Ptr<i32>, i32>, i32>(*get_copy_i32_i32_0(t))
            );
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleI32Allocator1).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodeMatcherPtrrtcvoid1 {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<Ptr<Node>>>,
        t: Ptr<tuple_1<Ptr<rt::c_void>>>,
        out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t_2 = f.call::<Ptr<rt::c_void>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Ptr<rt::c_void>>>(
                    get_copy_tuple_4(t)
                )
            );
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodeMatcherPtrrtcvoid0).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr1Vector {
    #[inline]
    pub unsafe fn call_1(
        self,
        f: CastAndAppendTransform<Ptr<Ptr<Node>>>,
        t: Ptr<TupleNode>,
        out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t_2 = f.call::<Ptr<Node>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>>(*get_copy_4_tuple(t))
            );
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr0Vector).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr2Vector {
    #[inline]
    pub unsafe fn call_2(
        self,
        f: CastAndAppendTransform<Ptr<Ptr<Node>>>,
        t: Ptr<TupleNode>,
        out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t_2 = f.call::<Ptr<Node>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>>(*get_copy_3_tuple(t))
            );
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr1Vector).call_1(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr3Vector {
    #[inline]
    pub unsafe fn call_3(
        self,
        f: CastAndAppendTransform<Ptr<Ptr<Node>>>,
        t: Ptr<TupleNode>,
        out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t_2 = f.call::<Ptr<Node>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>>(*get_copy_2_5(t))
            );
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr2Vector).call_2(f, t, out)
    }
}

impl TransformTupleValuesHelperI32Matcher {
    /// For each member of tuple 't', taken in order, evaluates '*out++ = f(t)'.
    /// Returns the final value of 'out' in case the caller needs it.
    #[inline]
    pub unsafe fn run_i32(
        f: CastAndAppendTransform<Ptr<i32>>,
        t: Ptr<TupleI32I32>,
        out: back_insert_iterator<VectorI32Matcher>,
    ) -> back_insert_iterator<VectorI32Matcher> {
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleI32Allocator2).call(f, t, out)
    }
}

impl IsNullMatcher {
    #[inline]
    pub unsafe fn match_and_explain_task(
        self,
        p: unique_ptr<Task, default_delete<Task>>,
        p2: Ptr<MatchResultListener>,
    ) -> bool {
        eq_unique_ptr(p, Ptr::null())
    }

    #[inline]
    pub unsafe fn match_and_explain_node(self, p: Ptr<Node>, p2: Ptr<MatchResultListener>) -> bool { p.is_null() }
}

/// String comparison for narrow or wide strings that can have embedded NUL
/// characters.
pub unsafe fn case_insensitive_string_equals(s1: Ptr<string>, s2: Ptr<string>) -> bool {
    // Are the heads equal?
    if !case_insensitive_c_string_equals(s1.c_str(), s2.c_str()) {
        return false;
    }
    // Skip the equal heads.
    let nul: i8 = 0;
    let i1 = s1.find_2(nul, 0);
    let i2 = s2.find_2(nul, 0);
    // Are we at the end of either s1 or s2?
    if i1 == usize::MAX || i2 == usize::MAX {
        return i1 == i2;
    }
    // Are the tails equal?
    rt::object!(string, t = s1.substr(i1.wrapping_add(1), usize::MAX));
    rt::object!(string, t_2 = s2.substr(i2.wrapping_add(1), usize::MAX));
    case_insensitive_string_equals(t, t_2)
}

// String matchers.

/// Implements equality-based string matchers like str_eq, StrCaseNe, and etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrEqualityMatcher {
    pub string: string,
    pub expect_eq: bool,
    pub case_sensitive: bool,
}

impl StrEqualityMatcher {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            string: string::new_copy(other.string.p()),
            expect_eq: other.expect_eq,
            case_sensitive: other.case_sensitive,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            string: string::new_copy(other.string.p()),
            expect_eq: other.expect_eq,
            case_sensitive: other.case_sensitive,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.string.destroy(); }

    #[inline]
    pub unsafe fn new(str_: Ptr<string>, expect_eq: bool, case_sensitive: bool) -> Self {
        Self { string: string::new_move(str_), expect_eq, case_sensitive }
    }

    /// Accepts pointer types, particularly:
    ///   const char*
    ///   char*
    ///   const wchar_t*
    ///   wchar_t*
    #[inline]
    pub unsafe fn match_and_explain(&self, s: Ptr<i8>, listener: Ptr<MatchResultListener>) -> bool {
        if s.is_null() {
            return !self.expect_eq;
        }
        self.match_and_explain_string(
            Ptr::to(&mut rt::scoped(string::with_value(s, rt::zeroed!(allocator<i8>))).0),
            listener,
        )
    }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain_string(&self, s: Ptr<string>, p2: Ptr<MatchResultListener>) -> bool {
        rt::scoped!(string, s2 = string::new_copy(s));
        let eq: bool = if self.case_sensitive {
            crate::lib::string::eq(s2.p(), self.string.p())
        } else {
            case_insensitive_string_equals(s2.p(), self.string.p())
        };
        self.expect_eq == eq
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.describe_to_helper(self.expect_eq, os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.describe_to_helper(!self.expect_eq, os); }

    #[inline]
    pub unsafe fn describe_to_helper(&self, expect_eq: bool, os: Ptr<ostream>) {
        print_str(os, if expect_eq { c"is ".p() } else { c"isn't ".p() });
        print_str(os, c"equal to ".p());
        if !self.case_sensitive {
            print_str(os, c"(ignoring case) ".p());
        }
        universal_print_string(self.string.p(), os);
    }
}

impl rt::Destroy for StrEqualityMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrEqualityMatcher) { StrEqualityMatcher::destroy(&*this) }
}

/// Implements the polymorphic has_substr(substring) matcher, which
/// can be used as a Matcher<T> as long as T can be converted to a
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasSubstrMatcher {
    pub substring: string,
}

impl HasSubstrMatcher {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { substring: string::new_copy(other.substring.p()) } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { substring: string::new_copy(other.substring.p()) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.substring.destroy(); }

    #[inline]
    pub unsafe fn new(substring: Ptr<string>) -> Self { Self { substring: string::new_copy(substring) } }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(&self, s: Ptr<string>, p2: Ptr<MatchResultListener>) -> bool {
        rt::scoped(string::new_copy(s)).0.find(self.substring.p(), 0) != usize::MAX
    }

    /// Describes what this matcher matches.
    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(os, c"has substring ".p());
        universal_print_string(self.substring.p(), os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        print_str(os, c"has no substring ".p());
        universal_print_string(self.substring.p(), os);
    }
}

impl rt::Destroy for HasSubstrMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut HasSubstrMatcher) { HasSubstrMatcher::destroy(&*this) }
}

/// Implements the polymorphic starts_with(substring) matcher, which
/// can be used as a Matcher<T> as long as T can be converted to a
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartsWithMatcher {
    pub prefix: string,
}

impl StartsWithMatcher {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { prefix: string::new_copy(other.prefix.p()) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { prefix: string::new_copy(other.prefix.p()) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.prefix.destroy(); }

    #[inline]
    pub unsafe fn new(prefix: Ptr<string>) -> Self { Self { prefix: string::new_copy(prefix) } }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(&self, s: Ptr<string>, p2: Ptr<MatchResultListener>) -> bool {
        rt::scoped!(string, s2 = string::new_copy(s));
        s2.length() >= self.prefix.length() && {
            rt::object!(string, t = s2.substr(0, self.prefix.length()));
            eq(t, self.prefix.p())
        }
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(os, c"starts with ".p());
        universal_print_string(self.prefix.p(), os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        print_str(os, c"doesn't start with ".p());
        universal_print_string(self.prefix.p(), os);
    }
}

impl rt::Destroy for StartsWithMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartsWithMatcher) { StartsWithMatcher::destroy(&*this) }
}

/// Implements the polymorphic ends_with(substring) matcher, which
/// can be used as a Matcher<T> as long as T can be converted to a
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndsWithMatcher {
    pub suffix: string,
}

impl EndsWithMatcher {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { suffix: string::new_copy(other.suffix.p()) } }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self { Self { suffix: string::new_copy(other.suffix.p()) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.suffix.destroy(); }

    #[inline]
    pub unsafe fn new(suffix: Ptr<string>) -> Self { Self { suffix: string::new_copy(suffix) } }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(&self, s: Ptr<string>, p2: Ptr<MatchResultListener>) -> bool {
        rt::scoped!(string, s2 = string::new_copy(s));
        s2.length() >= self.suffix.length() && {
            rt::object!(string, t = s2.substr(s2.length().wrapping_sub(self.suffix.length()), usize::MAX));
            eq(t, self.suffix.p())
        }
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(os, c"ends with ".p());
        universal_print_string(self.suffix.p(), os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        print_str(os, c"doesn't end with ".p());
        universal_print_string(self.suffix.p(), os);
    }
}

impl rt::Destroy for EndsWithMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut EndsWithMatcher) { EndsWithMatcher::destroy(&*this) }
}

/// Implements the all_of(m1, m2) matcher for a particular argument type
/// T. We do not nest it inside the BothOfMatcher class template, as
/// that will prevent different instantiations of BothOfMatcher from
/// sharing the same BothOfMatcherImpl<T> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllOfMatcherImpl {
    pub base: MatcherInterface<Ptr<Ptr<Node>>>,
    pub matchers: VectorNodeMatcher,
}

rt::derives!(AllOfMatcherImpl, base: MatcherInterface<Ptr<Ptr<Node>>>);

impl AllOfMatcherImpl {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ALL_OF_MATCHER_IMPL_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<Ptr<Node>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new(matchers: Ptr<VectorNodeMatcher>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<Ptr<Node>>>::new_node(),
            matchers: VectorNodeMatcher::new_move(matchers),
        };
        this.vptr = Ptr::new(rt::table!(ALL_OF_MATCHER_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(os, c"(".p());
        for i in 0..self.matchers.size() {
            if i != 0 {
                print_str(os, c") and (".p());
            }
            self.matchers.index(i).describe_to(os);
        }
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        print_str(os, c"(".p());
        for i in 0..self.matchers.size() {
            if i != 0 {
                print_str(os, c") or (".p());
            }
            self.matchers.index(i).describe_negation_to(os);
        }
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<Ptr<Node>>, listener: Ptr<MatchResultListener>) -> bool {
        if !listener.is_interested() {
            // Fast path to avoid unnecessary formatting.
            for matcher in rt::each(self.matchers.begin().__i, self.matchers.end().__i) {
                if !matcher.matches(x) {
                    return false;
                }
            }
            return true;
        }
        // This method uses matcher's explanation when explaining the result.
        // However, if matcher doesn't provide one, this method uses matcher's
        // description.
        rt::scoped!(string, all_match_result = string::new());
        let mut success = true;
        for matcher in rt::each(self.matchers.begin().__i, self.matchers.end().__i) {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first failed matcher.
            if !matcher.match_and_explain(x, slistener.cast()) {
                rt::object!(string, mut explanation = slistener.str());
                if !success {
                    // Already had a failure.
                    listener.shl_i8::<7>(Ptr::new(rt::literal(b", and \0")));
                }
                if !explanation.empty() {
                    listener.shl_string(explanation.p());
                } else {
                    rt::temp!(t, string);
                    listener
                        .shl_i8::<22>(Ptr::new(rt::literal(b"which doesn't match (\0")))
                        .shl_string({
                            self.describe(t.p(), matcher);
                            t.live()
                        })
                        .shl_i8::<2>(Ptr::new(rt::literal(b")\0")));
                }
                success = false;
                continue;
            }
            // Keep track of explanations in case all matchers succeed.
            rt::object!(string, mut explanation = slistener.str());
            if explanation.empty() {
                rt::object!(string, t = self.describe(matcher));
                explanation.assign_move(t);
            }
            if all_match_result.empty() {
                all_match_result.assign_str_str_2(explanation.p());
            } else if !explanation.empty() {
                all_match_result.add_assign_2(c", and ".p());
                all_match_result.add_assign(explanation.p());
            }
        }
        if success {
            listener.shl_string(all_match_result.p());
        }
        success
    }

    /// Returns matcher description as a string.
    #[inline]
    pub unsafe fn describe(&self, ret: Ptr<string>, matcher: Ptr<Matcher<Ptr<Node>>>) {
        rt::object!(listener = StringMatchResultListener::construct());
        matcher.describe_to(listener.stream());
        listener.str(ret);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllOfMatcherImplVtable {
    pub destroy: unsafe fn(*mut AllOfMatcherImpl),
    pub delete: unsafe fn(*mut AllOfMatcherImpl),
    pub describe_to: unsafe fn(*const AllOfMatcherImpl, *mut ostream),
    pub describe_negation_to: unsafe fn(*const AllOfMatcherImpl, *mut ostream),
    pub match_and_explain: unsafe fn(*const AllOfMatcherImpl, *const Ptr<Node>, *mut MatchResultListener) -> bool,
}

pub static ALL_OF_MATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<AllOfMatcherImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AllOfMatcherImplVtable {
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

impl VariadicMatcherAllOfMatcherImpl {
    #[inline]
    pub unsafe fn destroy(&self) { self.matchers.destroy(); }

    #[inline]
    pub unsafe fn create_variadic_matcher_node_matcher_0(
        &self,
        values: Ptr<VectorNodeMatcher>,
        p2: integral_constant<usize>,
    ) {
        {
            rt::object!(
                Matcher<Ptr<Node>>,
                t = safe_matcher_cast_matcher::<
                    Ptr<Node>,
                    Node,
                    Ptr<Node>,
                    MatcherCastImplMatcher<Ptr<Node>, Matcher<Ptr<Node>>>,
                >(get_copy_matcher_0(self.matchers.p()))
            );
            values.push_back_move_2(t);
        }
        self.create_variadic_matcher_node_matcher_1(values, rt::zeroed!(integral_constant<usize>));
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_node_matcher_1(
        &self,
        values: Ptr<VectorNodeMatcher>,
        p2: integral_constant<usize>,
    ) {
        rt::object!(
            Matcher<Ptr<Node>>,
            t = safe_matcher_cast_matcher::<
                Ptr<Node>,
                Node,
                Ptr<Node>,
                MatcherCastImplMatcher<Ptr<Node>, Matcher<Ptr<Node>>>,
            >(get_copy_matcher_1(self.matchers.p()))
        );
        values.push_back_move_2(t);
    }
}

impl VariadicMatcher<TupleStringEndsWithMatcher> {
    #[inline]
    pub unsafe fn destroy(&self) { self.matchers.destroy(); }

    #[inline]
    pub unsafe fn construct(
        &self,
        matchers: Ptr<PolymorphicMatcher<EndsWithMatcher>>,
        matchers_2: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
        matchers_3: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
        matchers_4: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
    ) {
        self.m().matchers =
            TupleStringEndsWithMatcher::with_4_values_string(matchers, matchers_2, matchers_3, matchers_4);
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_string_0(
        &self,
        values: Ptr<vector<MatcherString, allocator<MatcherString>>>,
        p2: integral_constant<usize>,
    ) {
        {
            rt::object!(
                MatcherString,
                t = safe_matcher_cast::<
                    PolymorphicMatcher<EndsWithMatcher>,
                    MatcherString,
                    Ptr<PolymorphicMatcher<EndsWithMatcher>>,
                    string,
                    false,
                    (),
                    (),
                    0,
                >(get_copy_0_3(self.matchers.p()))
            );
            values.push_back_move_2(t);
        }
        self.create_variadic_matcher_string_1(values, rt::zeroed!(integral_constant<usize>));
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_string_1(
        &self,
        values: Ptr<vector<MatcherString, allocator<MatcherString>>>,
        p2: integral_constant<usize>,
    ) {
        {
            rt::object!(
                MatcherString,
                t = safe_matcher_cast::<
                    PolymorphicMatcher<HasSubstrMatcher>,
                    MatcherString,
                    Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
                    string,
                    false,
                    (),
                    (),
                    0,
                >(get_copy_1_3(self.matchers.p()))
            );
            values.push_back_move_2(t);
        }
        self.create_variadic_matcher_string_2(values, rt::zeroed!(integral_constant<usize>));
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_string_2(
        &self,
        values: Ptr<vector<MatcherString, allocator<MatcherString>>>,
        p2: integral_constant<usize>,
    ) {
        {
            rt::object!(
                MatcherString,
                t = safe_matcher_cast::<
                    PolymorphicMatcher<HasSubstrMatcher>,
                    MatcherString,
                    Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
                    string,
                    false,
                    (),
                    (),
                    0,
                >(get_copy_2::<2, _, _, _, _, PolymorphicMatcher<HasSubstrMatcher>, 48>(
                    self.matchers.p()
                ))
            );
            values.push_back_move_2(t);
        }
        self.create_variadic_matcher_string_3(values, rt::zeroed!(integral_constant<usize>));
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_string_3(
        &self,
        values: Ptr<vector<MatcherString, allocator<MatcherString>>>,
        p2: integral_constant<usize>,
    ) {
        rt::object!(
            MatcherString,
            t = safe_matcher_cast::<
                PolymorphicMatcher<HasSubstrMatcher>,
                MatcherString,
                Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
                string,
                false,
                (),
                (),
                0,
            >(get_copy_2::<3, _, _, _, _, PolymorphicMatcher<HasSubstrMatcher>, 72>(self.matchers.p()))
        );
        values.push_back_move_2(t);
    }
}

impl VariadicMatcher<TupleStringHasSubstrMatcher> {
    #[inline]
    pub unsafe fn destroy(&self) { self.matchers.destroy(); }
}

impl VariadicMatcher<TupleI32I32> {
    #[inline]
    pub unsafe fn create_variadic_matcher_i32_0(&self, values: Ptr<VectorI32Matcher>, p2: integral_constant<usize>) {
        {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = safe_matcher_cast::<i32, Matcher<Ptr<i32>, i32>, i32, i32, true, (), (), 0>(*get_copy_i32_i32_0(
                    self.matchers.p()
                ))
            );
            values.push_back_move_2(t);
        }
        self.create_variadic_matcher_i32_1(values, rt::zeroed!(integral_constant<usize>));
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_i32_1(&self, values: Ptr<VectorI32Matcher>, p2: integral_constant<usize>) {
        rt::object!(
            Matcher<Ptr<i32>, i32>,
            t = safe_matcher_cast::<i32, Matcher<Ptr<i32>, i32>, i32, i32, true, (), (), 0>(*get_copy_i32_i32_1(
                self.matchers.p()
            ))
        );
        values.push_back_move_2(t);
    }
}

impl VariadicMatcher<tuple_2<Ptr<Node>, Ptr<Node>>> {
    #[inline]
    pub unsafe fn create_variadic_matcher_node_0(
        &self,
        values: Ptr<VectorNodeMatcher_2>,
        p2: integral_constant<usize>,
    ) {
        {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t = safe_matcher_cast::<
                    Ptr<Node>,
                    Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                    Ptr<Node>,
                    Ptr<Node>,
                    true,
                    (),
                    (),
                    0,
                >(*get_copy_ptr_0(self.matchers.p()))
            );
            values.push_back_move_2(t);
        }
        self.create_variadic_matcher_node_1(values, rt::zeroed!(integral_constant<usize>));
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_node_1(
        &self,
        values: Ptr<VectorNodeMatcher_2>,
        p2: integral_constant<usize>,
    ) {
        rt::object!(
            Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
            t = safe_matcher_cast::<Ptr<Node>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, Ptr<Node>, true, (), (), 0>(
                *get_copy_ptr_1(self.matchers.p())
            )
        );
        values.push_back_move_2(t);
    }
}

/// VariadicMatcher is used for the variadic implementation of
/// all_of(m_1, m_2, ...) and AnyOf(m_1, m_2, ...).
/// CombiningMatcher<T> is used to recursively combine the provided matchers
/// (of type Args...).
impl rt::Destroy for VariadicMatcherAllOfMatcherImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariadicMatcherAllOfMatcherImpl) { VariadicMatcherAllOfMatcherImpl::destroy(&*this) }
}

impl rt::Destroy for VariadicMatcher<TupleStringEndsWithMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariadicMatcher<TupleStringEndsWithMatcher>) {
        VariadicMatcher::<TupleStringEndsWithMatcher>::destroy(&*this)
    }
}

impl rt::Destroy for VariadicMatcher<TupleStringHasSubstrMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariadicMatcher<TupleStringHasSubstrMatcher>) {
        VariadicMatcher::<TupleStringHasSubstrMatcher>::destroy(&*this)
    }
}

impl AnyOfMatcherImpl<Ptr<i32>, Matcher<Ptr<i32>, i32>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ANY_OF_MATCHER_IMPL_I32_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<i32>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new(matchers: Ptr<VectorI32Matcher>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<i32>>::new_i32(),
            matchers: VectorI32Matcher::new_move(matchers),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ANY_OF_MATCHER_IMPL_I32_VTABLE));
        this
    }
}

impl AnyOfMatcherImpl<Ptr<string>, MatcherString> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ANY_OF_MATCHER_IMPL_STRING_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<string>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new(matchers: Ptr<vector<MatcherString, allocator<MatcherString>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<string>>::new_string(),
            matchers: vector::new_move(matchers),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ANY_OF_MATCHER_IMPL_STRING_VTABLE));
        this
    }
}

impl AnyOfMatcherImpl<Ptr<TryAbortResult>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ANY_OF_MATCHER_IMPL_TRY_ABORT_RESULT_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<TryAbortResult>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new(matchers: Ptr<VectorTryAbortResult>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<TryAbortResult>>::new_try_abort_result(),
            matchers: VectorTryAbortResult::new_move(matchers),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ANY_OF_MATCHER_IMPL_TRY_ABORT_RESULT_VTABLE));
        this
    }
}

impl AnyOfMatcherImpl<Ptr<Ptr<Node>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(ANY_OF_MATCHER_IMPL_NODE_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<Ptr<Node>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new(matchers: Ptr<VectorNodeMatcher_2>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<Ptr<Node>>>::new_node(),
            matchers: VectorNodeMatcher_2::new_move(matchers),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ANY_OF_MATCHER_IMPL_NODE_VTABLE));
        this
    }
}

/// Implements the AnyOf(m1, m2) matcher for a particular argument type
/// T.  We do not nest it inside the AnyOfMatcher class template, as
/// that will prevent different instantiations of AnyOfMatcher from
/// sharing the same EitherOfMatcherImpl<T> class.
pub static ANY_OF_MATCHER_IMPL_I32_VTABLE: rt::Const<(
    rt::VTable<AnyOfMatcherImplVtable<Matcher<Ptr<i32>, i32>, i32>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AnyOfMatcherImplVtable::<Matcher<Ptr<i32>, i32>, i32> {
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

pub static ANY_OF_MATCHER_IMPL_STRING_VTABLE: rt::Const<(rt::VTable<AnyOfMatcherImplVtable<MatcherString, string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AnyOfMatcherImplVtable::<MatcherString, string> {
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

pub static ANY_OF_MATCHER_IMPL_TRY_ABORT_RESULT_VTABLE: rt::Const<(
    rt::VTable<AnyOfMatcherImplVtable<Matcher<Ptr<TryAbortResult>, TryAbortResult>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AnyOfMatcherImplVtable::<Matcher<Ptr<TryAbortResult>, TryAbortResult>, TryAbortResult> {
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

pub static ANY_OF_MATCHER_IMPL_NODE_VTABLE: rt::Const<(
    rt::VTable<AnyOfMatcherImplVtable<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: AnyOfMatcherImplVtable::<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>> {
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

impl PredicateFormatterFromMatcher<string> {
    #[inline]
    pub unsafe fn destroy(&self) { self.matcher.destroy(); }
}

impl PredicateFormatterFromMatcher<EqMatcher<string>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.matcher.destroy(); }
}

impl PredicateFormatterFromMatcher<UnorderedElementsAreArrayMatcher> {
    #[inline]
    pub unsafe fn destroy(&self) { self.matcher.destroy(); }
}

impl PredicateFormatterFromMatcher<Matcher<Ptr<Node>>> {
    #[inline]
    pub unsafe fn from_node(m: Ptr<Matcher<Ptr<Node>>>) -> Self { Self { matcher: <Matcher<Ptr<Node>>>::new_move(m) } }
}

impl PredicateFormatterFromMatcherI32 {
    /// This template () operator allows a PredicateFormatterFromMatcher
    /// object to act as a predicate-formatter suitable for using with
    /// Google Test's EXPECT_PRED_FORMAT1() macro.
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<AssertionResult>, value_text: Ptr<i8>, x: Ptr<Vector<i32>>) {
        // We convert matcher to a Matcher<const T&> *now* instead of
        // when the PredicateFormatterFromMatcher object was constructed,
        // as matcher may be polymorphic (e.g. NotNull()) and we won't
        // know which type to instantiate it to until we actually see the
        // type of x here.
        //
        // We write safe_matcher_cast<const T&>(matcher) instead of
        // Matcher<const T&>(matcher), as the latter won't compile when
        // matcher has type Matcher<T> (e.g. An<int>()).
        // We don't write matcher_cast<const T&> either, as that allows
        // potentially unsafe downcasting of the matcher argument.
        rt::object!(MatcherI32Vector, mut matcher = safe_matcher_cast::<ElementsAreMatcher<tuple<i32, i32, i32>>, MatcherI32Vector, Ptr<ElementsAreMatcher<tuple<i32, i32, i32>>>, Vector<i32>, false, (), (), 0>(self.matcher.p()));
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if matcher.matches(x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Value of: ".p()),
                    value_text,
                ),
                c"\n".p(),
            ),
            c"Expected: ".p(),
        );
        matcher.describe_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if match_print_and_explain::<_, _, UniversalPrinter>(x, matcher.p(), listener.cast()) {
            print_str(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .p(),
            );
        }
        {
            rt::temp!(t, string);
            print_string(
                print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  Actual: ".p()),
                {
                    listener.str(t.p());
                    t.live()
                },
            );
        }
        rt::object!(AssertionResult, t = assertion_failure());
        rt::temp!(t_2, string);
        ret.construct_copy(t.shl::<string>({
            ss.str(t_2.p());
            t_2.live()
        }));
    }
}

/// For implementing ASSERT_THAT() and EXPECT_THAT().  The template
/// argument M must be a type that can be converted to a matcher.
impl rt::Destroy for PredicateFormatterFromMatcher<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<string>) {
        PredicateFormatterFromMatcher::<string>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<Matcher<Ptr<Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>) {
        PredicateFormatterFromMatcher::<Matcher<Ptr<Node>>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<Matcher<Status>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<Matcher<Status>>) {
        PredicateFormatterFromMatcher::<Matcher<Status>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<PolymorphicMatcher<EndsWithMatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<PolymorphicMatcher<EndsWithMatcher>>) {
        PredicateFormatterFromMatcher::<PolymorphicMatcher<EndsWithMatcher>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>) {
        PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<PolymorphicMatcher<StartsWithMatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<PolymorphicMatcher<StartsWithMatcher>>) {
        PredicateFormatterFromMatcher::<PolymorphicMatcher<StartsWithMatcher>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>) {
        PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>) {
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<i32>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>) {
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u16>>) {
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u16>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<ElementsAreArrayMatcher<Ptr<Node>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<Ptr<Node>>>) {
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<Ptr<Node>>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<EqMatcher<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<EqMatcher<string>>) {
        PredicateFormatterFromMatcher::<EqMatcher<string>>::destroy(&*this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<UnorderedElementsAreArrayMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<UnorderedElementsAreArrayMatcher>) {
        PredicateFormatterFromMatcher::<UnorderedElementsAreArrayMatcher>::destroy(&*this)
    }
}

/// A helper function for converting a matcher to a predicate-formatter
/// without the user needing to explicitly write the type.  This is
/// used for implementing ASSERT_THAT() and EXPECT_THAT().
/// Implementation detail: 'matcher' is received by-value to force decaying.
#[inline]
pub unsafe fn make_predicate_formatter_from_matcher(
    ret: Ptr<PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>>,
    matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    *ret.m() = {
        PredicateFormatterFromMatcher::<Matcher<Ptr<Node>>>::from_node(Ptr::to(
            &mut rt::scoped(<Matcher<Ptr<Node>>>::new_move(matcher)).0,
        ))
    };
}

/// Implements the polymorphic floating point equality matcher, which matches
/// two float values using ULP-based approximation or, optionally, a
/// user-specified epsilon.  The template is meant to be instantiated with
/// FloatType being either float or double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingEqMatcher {
    pub expected: f64,
    pub nan_eq_nan: bool,
    /// max_abs_error will be used for value comparison when >= 0.
    pub max_abs_error: f64,
}

impl FloatingEqMatcherImpl<Ptr<f64>> {
    #[inline]
    pub unsafe fn new(expected: f64, nan_eq_nan: bool, max_abs_error: f64) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<f64>>::new_f64(),
            expected,
            nan_eq_nan,
            max_abs_error,
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(FLOATING_EQ_MATCHER_IMPL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, value: Ptr<f64>, listener: Ptr<MatchResultListener>) -> bool {
        let actual = Double::new(*value);
        let expected = Double::new(self.expected);
        // Compares NaNs first, if nan_eq_nan is true.
        if actual.is_nan() || expected.is_nan() {
            if actual.is_nan() && expected.is_nan() {
                return self.nan_eq_nan;
            }
            // One is nan; the other is not nan.
            return false;
        }
        if self.has_max_abs_error() {
            // We perform an equality check so that inf will match inf, regardless
            // of error bounds.  If the result of value - expected would result in
            // overflow or if either value is inf, the default result is infinity,
            // which should only match if max_abs_error is also infinity.
            if *value == self.expected {
                return true;
            }
            let diff = *value - self.expected;
            if rt::math::fabs(diff) <= self.max_abs_error {
                return true;
            }
            if listener.is_interested() {
                listener
                    .shl_i8::<10>(Ptr::new(rt::literal(b"which is \0")))
                    .shl(diff.p())
                    .shl_i8::<7>(Ptr::new(rt::literal(b" from \0")))
                    .shl(self.expected.p());
            }
            false
        } else {
            actual.almost_equals(expected.p())
        }
    }
}

impl FloatingEqMatcherImpl<f64> {
    #[inline]
    pub unsafe fn new(expected: f64, nan_eq_nan: bool, max_abs_error: f64) -> Self {
        let mut this =
            Self { base: MatcherInterface::<f64>::new_f64(), expected, nan_eq_nan, max_abs_error, _of: PhantomData };
        this.vptr = Ptr::new(rt::table!(FLOATING_EQ_MATCHER_IMPL_2_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, value: f64, listener: Ptr<MatchResultListener>) -> bool {
        let actual = Double::new(value);
        let expected = Double::new(self.expected);
        // Compares NaNs first, if nan_eq_nan is true.
        if actual.is_nan() || expected.is_nan() {
            if actual.is_nan() && expected.is_nan() {
                return self.nan_eq_nan;
            }
            // One is nan; the other is not nan.
            return false;
        }
        if self.has_max_abs_error() {
            // We perform an equality check so that inf will match inf, regardless
            // of error bounds.  If the result of value - expected would result in
            // overflow or if either value is inf, the default result is infinity,
            // which should only match if max_abs_error is also infinity.
            if value == self.expected {
                return true;
            }
            let diff = value - self.expected;
            if rt::math::fabs(diff) <= self.max_abs_error {
                return true;
            }
            if listener.is_interested() {
                listener
                    .shl_i8::<10>(Ptr::new(rt::literal(b"which is \0")))
                    .shl(diff.p())
                    .shl_i8::<7>(Ptr::new(rt::literal(b" from \0")))
                    .shl(self.expected.p());
            }
            false
        } else {
            actual.almost_equals(expected.p())
        }
    }
}

impl FloatingEqMatcher {
    /// Constructor for FloatingEqMatcher.
    /// The matcher's input will be compared with expected.  The matcher treats two
    /// NANs as equal if nan_eq_nan is true.  Otherwise, under IEEE standards,
    /// equality comparisons between NANs will always return false.  We specify a
    /// negative max_abs_error term to indicate that ULP-based approximation will
    /// be used for comparison.
    #[inline]
    pub unsafe fn new(expected: f64, nan_eq_nan: bool) -> Self { Self { expected, nan_eq_nan, max_abs_error: -1.0 } }

    /// The following 3 type conversion operators allow FloatEq(expected) and
    /// NanSensitiveFloatEq(expected) to be used as a Matcher<float>, a
    /// Matcher<const float&>, or a Matcher<float&>, but nothing else.
    #[inline]
    pub unsafe fn to_matcher(&self, ret: Ptr<Matcher<f64>>) {
        make_matcher(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<FloatingEqMatcherImpl<f64>>()).cast::<FloatingEqMatcherImpl<f64>>(),
                FloatingEqMatcherImpl::<f64>::new(self.expected, self.nan_eq_nan, self.max_abs_error),
            )
            .cast(),
        );
    }

    #[inline]
    pub unsafe fn to_matcher_2(&self, ret: Ptr<Matcher<Ptr<f64>, f64>>) {
        gtest_matchers::make_matcher(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<FloatingEqMatcherImpl<Ptr<f64>>>())
                    .cast::<FloatingEqMatcherImpl<Ptr<f64>>>(),
                FloatingEqMatcherImpl::<Ptr<f64>>::new(self.expected, self.nan_eq_nan, self.max_abs_error),
            )
            .cast(),
        );
    }
}

/// Implements floating point equality matcher as a Matcher<T>.
pub static FLOATING_EQ_MATCHER_IMPL_VTABLE: rt::Const<
    (rt::VTable<FloatingEqMatcherImplVtable<Ptr<f64>, *const f64>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FloatingEqMatcherImplVtable::<Ptr<f64>, *const f64> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        _of: PhantomData,
    },
},));

pub static FLOATING_EQ_MATCHER_IMPL_2_VTABLE: rt::Const<(rt::VTable<FloatingEqMatcherImplVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FloatingEqMatcherImplVtable::<f64, f64> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(p1, Ptr::new(p2)) },
            _of: PhantomData,
        },
    },));

/// Implements the Field() matcher for matching a field (i.e. member
/// variable) of an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldMatcher {
    pub field: isize,
    pub matcher: Matcher<Ptr<EmbedderStackState>, EmbedderStackState>,
    /// Contains either "whose given field " if the name of the field is unknown
    /// or "whose field `name_of_field` " if the name is known.
    pub whose_field: string,
}

impl FieldMatcher {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            field: other.field,
            matcher: Matcher::<Ptr<EmbedderStackState>, EmbedderStackState>::new_copy(other.matcher.p()),
            whose_field: string::new_copy(other.whose_field.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.whose_field.destroy();
        self.matcher.destroy();
    }

    #[inline]
    pub unsafe fn new(field: isize, matcher: Ptr<Matcher<Ptr<EmbedderStackState>, EmbedderStackState>>) -> Self {
        Self {
            field,
            matcher: Matcher::<Ptr<EmbedderStackState>, EmbedderStackState>::new_copy(matcher),
            whose_field: string::with_value(c"whose given field ".p(), rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_string(print_str(os, c"is an object ".p()), self.whose_field.p());
        self.matcher.describe_to(os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        print_string(print_str(os, c"is an object ".p()), self.whose_field.p());
        self.matcher.describe_negation_to(os);
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, value: Ptr<GCConfig>, listener: Ptr<MatchResultListener>) -> bool {
        // FIXME: The dispatch on std::is_pointer was introduced as a workaround for
        // a compiler bug, and can now be removed.
        self.match_and_explain_impl(rt::zeroed!(false_type), value, listener)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl(
        &self,
        p1: false_type,
        obj: Ptr<GCConfig>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        listener.shl_string(self.whose_field.p()).shl_i8::<4>(Ptr::new(rt::literal(b"is \0")));
        match_print_and_explain_2(obj.cast::<u8>().offset(self.field).cast(), self.matcher.p(), listener)
    }
}

impl rt::Destroy for FieldMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut FieldMatcher) { FieldMatcher::destroy(&*this) }
}

impl QuantifierMatcherImpl<Ptr<NodeVector>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(QUANTIFIER_MATCHER_IMPL_NODE_VECTOR_VTABLE));
        self.inner_matcher.destroy();
        MatcherInterface::<Ptr<NodeVector>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, inner_matcher: Ptr<Node>) {
        *self.p().cast::<MatcherInterface<Ptr<NodeVector>>>().m() =
            MatcherInterface::<Ptr<NodeVector>>::new_node_vector();
        self.m().vptr = Ptr::new(rt::table!(QUANTIFIER_MATCHER_IMPL_NODE_VECTOR_VTABLE));
        safe_matcher_cast::<Ptr<Node>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, Ptr<Node>, true, (), (), 0>(
            self.inner_matcher.p(),
            inner_matcher,
        );
    }

    /// Checks whether:
    /// * All elements in the container match, if all_elements_should_match.
    /// * Any element in the container matches, if !all_elements_should_match.
    #[inline]
    pub unsafe fn match_and_explain_impl(
        &self,
        all_elements_should_match: bool,
        container: Ptr<NodeVector>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        let stl_container = container;
        let mut i: usize = 0;
        let mut it = stl_container.begin();
        while it != stl_container.end() {
            {
                rt::object!(inner_listener = StringMatchResultListener::construct());
                let matches = self.inner_matcher.match_and_explain(it, inner_listener.cast());
                if matches != all_elements_should_match {
                    listener.shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0"))).shl(i.p()).shl_3::<Ptr<i8>, _>(
                        Ptr::to(&mut if matches { c" matches".p() } else { c" doesn't match".p() }),
                    );
                    {
                        rt::object!(string, t = inner_listener.str());
                        print_if_not_empty(t, listener.stream());
                    }
                    return !all_elements_should_match;
                }
            }
            it = it.add(1);
            i = i.wrapping_add(1);
        }
        all_elements_should_match
    }
}

impl QuantifierMatcherImpl<Ptr<NodeUses>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(QUANTIFIER_MATCHER_IMPL_NODE_USES_VTABLE));
        self.inner_matcher.destroy();
        MatcherInterface::<Ptr<NodeUses>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, inner_matcher: Ptr<Node>) {
        *self.p().cast::<MatcherInterface<Ptr<NodeUses>>>().m() = MatcherInterface::<Ptr<NodeUses>>::new_node_uses();
        self.m().vptr = Ptr::new(rt::table!(QUANTIFIER_MATCHER_IMPL_NODE_USES_VTABLE));
        safe_matcher_cast::<Ptr<Node>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, Ptr<Node>, true, (), (), 0>(
            self.inner_matcher.p(),
            inner_matcher,
        );
    }

    #[inline]
    pub unsafe fn match_and_explain_impl(
        &self,
        all_elements_should_match: bool,
        container: Ptr<NodeUses>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        let stl_container = container;
        let mut i: usize = 0;
        let it = stl_container.begin();
        while it.ne(stl_container.end()) {
            {
                rt::object!(inner_listener = StringMatchResultListener::construct());
                let matches = self.inner_matcher.match_and_explain(Ptr::to(&mut it.deref()), inner_listener.cast());
                if matches != all_elements_should_match {
                    listener.shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0"))).shl(i.p()).shl_3::<Ptr<i8>, _>(
                        Ptr::to(&mut if matches { c" matches".p() } else { c" doesn't match".p() }),
                    );
                    {
                        rt::object!(string, t = inner_listener.str());
                        print_if_not_empty(t, listener.stream());
                    }
                    return !all_elements_should_match;
                }
            }
            it.inc();
            i = i.wrapping_add(1);
        }
        all_elements_should_match
    }
}

/// Holds the logic common to ContainsMatcherImpl and EachMatcherImpl.
pub static QUANTIFIER_MATCHER_IMPL_NODE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<QuantifierMatcherImplVtable<NodeVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: QuantifierMatcherImplVtable::<NodeVector> {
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
    },
},));

pub static QUANTIFIER_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(rt::VTable<QuantifierMatcherImplVtable<NodeUses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: QuantifierMatcherImplVtable::<NodeUses> {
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
        },
    },));

impl ContainsMatcherImpl<Ptr<NodeVector>> {
    #[inline]
    pub unsafe fn construct(&self, inner_matcher: Ptr<Node>) {
        QuantifierMatcherImpl::<Ptr<NodeVector>>::construct(self, inner_matcher);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTAINS_MATCHER_IMPL_NODE_VECTOR_VTABLE));
    }
}

impl ContainsMatcherImpl<Ptr<NodeUses>> {
    #[inline]
    pub unsafe fn construct(&self, inner_matcher: Ptr<Node>) {
        QuantifierMatcherImpl::<Ptr<NodeUses>>::construct(self, inner_matcher);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(CONTAINS_MATCHER_IMPL_NODE_USES_VTABLE));
    }
}

/// Implements Contains(element_matcher) for the given argument type Container.
/// Symmetric to EachMatcherImpl.
pub static CONTAINS_MATCHER_IMPL_NODE_VECTOR_VTABLE: rt::Const<(rt::VTable<ContainsMatcherImplVtable<NodeVector>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ContainsMatcherImplVtable::<NodeVector> {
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

pub static CONTAINS_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(rt::VTable<ContainsMatcherImplVtable<NodeUses>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ContainsMatcherImplVtable::<NodeUses> {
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

/// Implements polymorphic Contains(element_matcher).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsMatcher {
    pub inner_matcher: Ptr<Node>,
}

impl ContainsMatcher {
    #[inline]
    pub unsafe fn new(m: Ptr<Node>) -> Self { Self { inner_matcher: m } }
}

impl ElementsAreMatcherImpl<Ptr<span<i32>>> {
    #[inline]
    pub unsafe fn destroy_i32_span(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<span<i32>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn destroy_i32_span_2(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_2_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<span<i32>>>::destroy(self);
    }

    /// Constructs the matcher from a sequence of element values or
    /// element matchers.
    #[inline]
    pub unsafe fn new_i32_span_ptr(first: __wrap_iter<Ptr<i32>>, last: __wrap_iter<Ptr<i32>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<span<i32>>>::new_i32_span(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<Matcher<Ptr<i32>, i32>, i32, MatcherCastImpl<Ptr<i32>, i32>, true, (), (), 0>(
                    *first.post_inc(0).deref()
                )
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn new_i32_span_matcher(
        first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<span<i32>>>::new_i32_span(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<
                    Matcher<Ptr<i32>, i32>,
                    Ptr<Matcher<Ptr<i32>, i32>>,
                    MatcherCastImplMatcher<Ptr<i32>, Matcher<Ptr<i32>, i32>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn new_i32_span_ptr_2(first: __wrap_iter<Ptr<i32>>, last: __wrap_iter<Ptr<i32>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<span<i32>>>::new_i32_span_2(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_2_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<Matcher<Ptr<i32>, i32>, i32, MatcherCastImpl<Ptr<i32>, i32>, true, (), (), 0>(
                    *first.post_inc(0).deref()
                )
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn new_i32_span_matcher_2(
        first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<span<i32>>>::new_i32_span_2(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_2_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<
                    Matcher<Ptr<i32>, i32>,
                    Ptr<Matcher<Ptr<i32>, i32>>,
                    MatcherCastImplMatcher<Ptr<i32>, Matcher<Ptr<i32>, i32>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }
}

impl ElementsAreMatcherImpl<Ptr<vector<i32, allocator<i32>>>> {
    #[inline]
    pub unsafe fn destroy_i32_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_3_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<vector<i32, allocator<i32>>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_i32_vector(
        first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<vector<i32, allocator<i32>>>>::new_i32_vector(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_3_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<
                    Matcher<Ptr<i32>, i32>,
                    Ptr<Matcher<Ptr<i32>, i32>>,
                    MatcherCastImplMatcher<Ptr<i32>, Matcher<Ptr<i32>, i32>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }
}

impl ElementsAreMatcherImplString {
    #[inline]
    pub unsafe fn destroy_string(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_STRING_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<vector<string, allocator<string>>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_string(first: __wrap_iter<Ptr<MatcherString>>, last: __wrap_iter<Ptr<MatcherString>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<vector<string, allocator<string>>>>::new_string_vector(),
            matchers: vector::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_STRING_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                MatcherString,
                t = matcher_cast::<
                    MatcherString,
                    Ptr<MatcherString>,
                    MatcherCastImplMatcher<Ptr<string>, MatcherString>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(
        &self,
        container: Ptr<vector<string, allocator<string>>>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter(it, stl_container.end()) && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(it.deref(), s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(it.deref());
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it.inc();
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter(it, stl_container.end()) {
            actual_count = actual_count.wrapping_add(1);
            it.inc();
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it.inc();
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, string);
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            print_to_string_string(t.p(), unmatched_it.deref());
                            t.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplU8 {
    #[inline]
    pub unsafe fn destroy_u8(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<vector<u8, allocator<u8>>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_u8_str(first: __wrap_iter<Ptr<u8>>, last: __wrap_iter<Ptr<u8>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<vector<u8, allocator<u8>>>>::new_u8(),
            matchers: VectorU8Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<u8>, u8>,
                t = matcher_cast::<Matcher<Ptr<u8>, u8>, u8, MatcherCastImpl<Ptr<u8>, u8>, true, (), (), 0>(
                    *first.post_inc(0).deref()
                )
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn new_u8_u8(
        first: __wrap_iter<Ptr<Matcher<Ptr<u8>, u8>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<u8>, u8>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<vector<u8, allocator<u8>>>>::new_u8(),
            matchers: VectorU8Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<u8>, u8>,
                t = matcher_cast::<
                    Matcher<Ptr<u8>, u8>,
                    Ptr<Matcher<Ptr<u8>, u8>>,
                    MatcherCastImplMatcher<Ptr<u8>, Matcher<Ptr<u8>, u8>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn match_and_explain_u8(
        &self,
        container: Ptr<vector<u8, allocator<u8>>>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter(it, stl_container.end()) && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(it.deref(), s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(it.deref());
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it.inc();
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter(it, stl_container.end()) {
            actual_count = actual_count.wrapping_add(1);
            it.inc();
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it.inc();
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, string);
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            print_to_string_u8(t.p(), unmatched_it.deref());
                            t.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplU16 {
    #[inline]
    pub unsafe fn destroy_u16(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U16_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<vector<u16, allocator<u16>>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_u16(first: __wrap_iter<Ptr<u16>>, last: __wrap_iter<Ptr<u16>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<vector<u16, allocator<u16>>>>::new_u16(),
            matchers: VectorU16Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U16_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<u16>, u16>,
                t = matcher_cast::<Matcher<Ptr<u16>, u16>, u16, MatcherCastImpl<Ptr<u16>, u16>, true, (), (), 0>(
                    *first.post_inc(0).deref()
                )
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }
}

impl ElementsAreMatcherImplU32 {
    #[inline]
    pub unsafe fn destroy_u32_array(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U32_ARRAY_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<[u32; 4]>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_u32_array(
        first: __wrap_iter<Ptr<Matcher<Ptr<u32>, u32>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<u32>, u32>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<[u32; 4]>>::new_u32_array(),
            matchers: VectorU32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U32_ARRAY_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<u32>, u32>,
                t = matcher_cast::<
                    Matcher<Ptr<u32>, u32>,
                    Ptr<Matcher<Ptr<u32>, u32>>,
                    MatcherCastImplMatcher<Ptr<u32>, Matcher<Ptr<u32>, u32>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, container: Ptr<[u32; 4]>, listener: Ptr<MatchResultListener>) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        rt::object!(NativeArray, mut stl_container = StlContainerView::const_reference(container));
        let mut it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != stl_container.end() && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(it, s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(it);
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it = it.add(1);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it != stl_container.end() {
            actual_count = actual_count.wrapping_add(1);
            it = it.add(1);
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it = unmatched_it.add(1);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, string);
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            print_to_string_2(t.p(), unmatched_it);
                            t.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<Ptr<Vector<i32>>> {
    #[inline]
    pub unsafe fn destroy_i32_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<Vector<i32>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn destroy_i32_vector_2(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_2_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<Vector<i32>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_i32_vector_ptr(first: __wrap_iter<Ptr<i32>>, last: __wrap_iter<Ptr<i32>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<Vector<i32>>>::new_i32_vector(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<Matcher<Ptr<i32>, i32>, i32, MatcherCastImpl<Ptr<i32>, i32>, true, (), (), 0>(
                    *first.post_inc(0).deref()
                )
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn new_i32_vector_matcher(
        first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<Vector<i32>>>::new_i32_vector(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<
                    Matcher<Ptr<i32>, i32>,
                    Ptr<Matcher<Ptr<i32>, i32>>,
                    MatcherCastImplMatcher<Ptr<i32>, Matcher<Ptr<i32>, i32>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn new_i32_vector_matcher_2(
        first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<Vector<i32>>>::new_i32_vector_2(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_2_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<
                    Matcher<Ptr<i32>, i32>,
                    Ptr<Matcher<Ptr<i32>, i32>>,
                    MatcherCastImplMatcher<Ptr<i32>, Matcher<Ptr<i32>, i32>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }
}

impl ElementsAreMatcherImpl<Ptr<BasicBlockVector>, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>> {
    #[inline]
    pub unsafe fn destroy_basic_block_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VECTOR_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<BasicBlockVector>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_basic_block_vector(
        first: __wrap_iter<Ptr<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<BasicBlockVector>>::new_basic_block_vector(),
            matchers: VectorBasicBlock::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VECTOR_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>,
                t = matcher_cast::<
                    Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>,
                    Ptr<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>,
                    MatcherCastImplMatcher<Ptr<Ptr<BasicBlock>>, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(
        &self,
        container: Ptr<BasicBlockVector>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let mut it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != stl_container.end() && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(it, s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(it);
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it = it.add(1);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it != stl_container.end() {
            actual_count = actual_count.wrapping_add(1);
            it = it.add(1);
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it = unmatched_it.add(1);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, string);
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            print_to_string_ptr(t.p(), unmatched_it);
                            t.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<Ptr<BasicBlock>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> {
    #[inline]
    pub unsafe fn destroy_basic_block(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<BasicBlock>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_basic_block(
        first: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<BasicBlock>>::new_basic_block(),
            matchers: VectorNodeMatcher_2::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t = matcher_cast::<
                    Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                    Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
                    MatcherCastImplMatcher<Ptr<Ptr<Node>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, container: Ptr<BasicBlock>, listener: Ptr<MatchResultListener>) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let mut it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != stl_container.end() && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(it, s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(it);
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it = it.add(1);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it != stl_container.end() {
            actual_count = actual_count.wrapping_add(1);
            it = it.add(1);
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it = unmatched_it.add(1);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, string);
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            print_to_string_ptr(t.p(), unmatched_it);
                            t.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<Ptr<NodeInputs>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> {
    #[inline]
    pub unsafe fn destroy_node_inputs(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<NodeInputs>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_node_inputs_matcher(
        first: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<NodeInputs>>::new_node_inputs(),
            matchers: VectorNodeMatcher_2::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t = matcher_cast::<
                    Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                    Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
                    MatcherCastImplMatcher<Ptr<Ptr<Node>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn new_node_inputs_ptr(first: __wrap_iter<Ptr<Ptr<Node>>>, last: __wrap_iter<Ptr<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<NodeInputs>>::new_node_inputs(),
            matchers: VectorNodeMatcher_2::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t = matcher_cast::<
                    Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                    Ptr<Node>,
                    MatcherCastImpl<Ptr<Ptr<Node>>, Ptr<Node>>,
                    true,
                    (),
                    (),
                    0,
                >(*first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, container: Ptr<NodeInputs>, listener: Ptr<MatchResultListener>) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it.ne(stl_container.end()) && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(Ptr::to(&mut it.deref()), s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(Ptr::to(&mut it.deref()));
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it.inc();
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it.ne(stl_container.end()) {
            actual_count = actual_count.wrapping_add(1);
            it.inc();
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it.inc();
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    let mut t = rt::room!(Ptr<Node>);
                    rt::temp!(t_2, string);
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            t = unmatched_it.deref();
                            print_to_string_ptr(t_2.p(), t.p());
                            t_2.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<Ptr<NodeUses>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> {
    #[inline]
    pub unsafe fn destroy_node_uses(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<NodeUses>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_node_uses(
        first: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<NodeUses>>::new_node_uses(),
            matchers: VectorNodeMatcher_2::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t = matcher_cast::<
                    Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                    Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
                    MatcherCastImplMatcher<Ptr<Ptr<Node>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, container: Ptr<NodeUses>, listener: Ptr<MatchResultListener>) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it.ne(stl_container.end()) && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(Ptr::to(&mut it.deref()), s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(Ptr::to(&mut it.deref()));
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it.inc();
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it.ne(stl_container.end()) {
            actual_count = actual_count.wrapping_add(1);
            it.inc();
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it.inc();
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    let mut t = rt::room!(Ptr<Node>);
                    rt::temp!(t_2, string);
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            t = unmatched_it.deref();
                            print_to_string_ptr(t_2.p(), t.p());
                            t_2.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<Ptr<BitMask<u32, 16>>> {
    #[inline]
    pub unsafe fn destroy_u32_bit_mask(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U32_BIT_MASK_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<BitMask<u32, 16>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_u32_bit_mask(
        first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<BitMask<u32, 16>>>::new_u32_bit_mask(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U32_BIT_MASK_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<
                    Matcher<Ptr<i32>, i32>,
                    Ptr<Matcher<Ptr<i32>, i32>>,
                    MatcherCastImplMatcher<Ptr<i32>, Matcher<Ptr<i32>, i32>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }
}

impl ElementsAreMatcherImpl<Ptr<BitMask<usize, 8, 3>>> {
    #[inline]
    pub unsafe fn destroy_usize(&self) {
        self.m().vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_USIZE_VTABLE));
        self.matchers.destroy_2();
        MatcherInterface::<Ptr<BitMask<usize, 8, 3>>>::destroy(self);
    }

    #[inline]
    pub unsafe fn new_usize(
        first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<Ptr<BitMask<usize, 8, 3>>>::new_usize(),
            matchers: VectorI32Matcher::new(),
            _of: PhantomData,
        };
        this.vptr = Ptr::new(rt::table!(ELEMENTS_ARE_MATCHER_IMPL_USIZE_VTABLE));
        while !eq_wrap_iter(first, last) {
            rt::object!(
                Matcher<Ptr<i32>, i32>,
                t = matcher_cast::<
                    Matcher<Ptr<i32>, i32>,
                    Ptr<Matcher<Ptr<i32>, i32>>,
                    MatcherCastImplMatcher<Ptr<i32>, Matcher<Ptr<i32>, i32>>,
                    false,
                    (),
                    (),
                    0,
                >(first.post_inc(0).deref())
            );
            this.matchers.push_back_move_2(t);
        }
        this
    }
}

/// Implements elements_are() and elements_are_array().
pub static ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableI32Span>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ElementsAreMatcherImplVtableI32Span {
            destroy: |p0| unsafe { (*p0).destroy_i32_span() },
            delete: |p0| unsafe {
                (*p0).destroy_i32_span();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to::<i32>(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<i32>(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_2_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableI32Span>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ElementsAreMatcherImplVtableI32Span {
            destroy: |p0| unsafe { (*p0).destroy_i32_span_2() },
            delete: |p0| unsafe {
                (*p0).destroy_i32_span_2();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to::<i32>(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<i32>(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_3_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtableI32Vector>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsAreMatcherImplVtableI32Vector {
        destroy: |p0| unsafe { (*p0).destroy_i32_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_i32_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to::<i32>(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<i32>(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_STRING_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableString>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ElementsAreMatcherImplVtableString {
            destroy: |p0| unsafe { (*p0).destroy_string() },
            delete: |p0| unsafe {
                (*p0).destroy_string();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to::<string>(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<string>(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableU8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ElementsAreMatcherImplVtableU8 {
            destroy: |p0| unsafe { (*p0).destroy_u8() },
            delete: |p0| unsafe {
                (*p0).destroy_u8();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to::<u8>(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<u8>(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain_u8(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_U16_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableU16>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ElementsAreMatcherImplVtableU16 {
            destroy: |p0| unsafe { (*p0).destroy_u16() },
            delete: |p0| unsafe {
                (*p0).destroy_u16();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to::<u16>(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<u16>(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableU32Array>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ElementsAreMatcherImplVtableU32Array {
            destroy: |p0| unsafe { (*p0).destroy_u32_array() },
            delete: |p0| unsafe {
                (*p0).destroy_u32_array();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to::<u32>(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<u32>(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtableI32Vector_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsAreMatcherImplVtableI32Vector_2 {
        destroy: |p0| unsafe { (*p0).destroy_i32_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_i32_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to::<i32>(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<i32>(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_2_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtableI32Vector_2>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsAreMatcherImplVtableI32Vector_2 {
        destroy: |p0| unsafe { (*p0).destroy_i32_vector_2() },
        delete: |p0| unsafe {
            (*p0).destroy_i32_vector_2();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to::<i32>(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<i32>(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, BasicBlockVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsAreMatcherImplVtable::<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, BasicBlockVector> {
        destroy: |p0| unsafe { (*p0).destroy_basic_block_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_basic_block_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to::<Ptr<BasicBlock>>(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<Ptr<BasicBlock>>(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, BasicBlock>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsAreMatcherImplVtable::<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, BasicBlock> {
        destroy: |p0| unsafe { (*p0).destroy_basic_block() },
        delete: |p0| unsafe {
            (*p0).destroy_basic_block();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to::<Ptr<Node>>(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<Ptr<Node>>(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, NodeInputs>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsAreMatcherImplVtable::<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, NodeInputs> {
        destroy: |p0| unsafe { (*p0).destroy_node_inputs() },
        delete: |p0| unsafe {
            (*p0).destroy_node_inputs();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to::<Ptr<Node>>(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<Ptr<Node>>(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, NodeUses>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsAreMatcherImplVtable::<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, NodeUses> {
        destroy: |p0| unsafe { (*p0).destroy_node_uses() },
        delete: |p0| unsafe {
            (*p0).destroy_node_uses();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to::<Ptr<Node>>(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<Ptr<Node>>(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_U32_BIT_MASK_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtableU32BitMask>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ElementsAreMatcherImplVtableU32BitMask {
        destroy: |p0| unsafe { (*p0).destroy_u32_bit_mask() },
        delete: |p0| unsafe {
            (*p0).destroy_u32_bit_mask();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to::<i32>(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<i32>(Ptr::new(p1)) },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_USIZE_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableUsize>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ElementsAreMatcherImplVtableUsize {
            destroy: |p0| unsafe { (*p0).destroy_usize() },
            delete: |p0| unsafe {
                (*p0).destroy_usize();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to::<i32>(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe { (*p0).describe_negation_to::<i32>(Ptr::new(p1)) },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

impl UnorderedElementsAreMatcherImpl<Ptr<MapI32UseCounterFeature>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_USE_COUNTER_FEATURE_VTABLE));
        self.matchers.destroy_2();
        self.base_unordered_elements_are_matcher_impl_base.destroy();
        MatcherInterface::<Ptr<MapI32UseCounterFeature>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        matcher_flags: UnorderedMatcherRequireFlags,
        first: __wrap_iter<Ptr<pair<UseCounterFeature, i32>>>,
        last: __wrap_iter<Ptr<pair<UseCounterFeature, i32>>>,
    ) {
        *self.p().cast::<MatcherInterface<Ptr<MapI32UseCounterFeature>>>().m() =
            MatcherInterface::<Ptr<MapI32UseCounterFeature>>::new_use_counter_feature();
        self.m().base_unordered_elements_are_matcher_impl_base =
            UnorderedElementsAreMatcherImplBase::new(matcher_flags);
        self.m().vptr = Ptr::new(rt::table!(UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_USE_COUNTER_FEATURE_VTABLE));
        self.m().matchers = vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::new();
        while !eq_wrap_iter(first, last) {
            {
                rt::object!(
                    MatcherUseCounterFeature,
                    t = matcher_cast::<
                        MatcherUseCounterFeature,
                        pair<UseCounterFeature, i32>,
                        MatcherCastImplUseCounterFeature,
                        true,
                        (),
                        (),
                        0,
                    >(*first.deref())
                );
                self.matchers.push_back_move_2(t);
            }
            first.inc();
        }
        for m in rt::each(self.matchers.begin_mut().__i, self.matchers.end_mut().__i) {
            self.base_unordered_elements_are_matcher_impl_base
                .matcher_describers()
                .push_back_move(MatcherBaseUseCounterFeature::get_describer(&*m));
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        &self,
        container: Ptr<MapI32UseCounterFeature>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        let stl_container = container;
        rt::scoped!(vector<string, allocator<string>>, element_printouts = vector::<string, allocator<string>>::new());
        rt::object!(MatchMatrix, mut matrix = self.analyze_elements(stl_container.begin_2(), stl_container.end_3(), element_printouts.p(), listener));
        self.base_unordered_elements_are_matcher_impl_base.verify_match_matrix(
            element_printouts.p(),
            matrix.p(),
            listener,
        ) && self.base_unordered_elements_are_matcher_impl_base.find_pairing(matrix.p(), listener)
    }

    #[inline]
    pub unsafe fn analyze_elements(
        &self,
        ret: Ptr<MatchMatrix>,
        elem_first: MapConstIteratorI32UseCounterFeature,
        elem_last: MapConstIteratorI32UseCounterFeature,
        element_printouts: Ptr<vector<string, allocator<string>>>,
        listener: Ptr<MatchResultListener>,
    ) {
        element_printouts.clear_2();
        rt::scoped!(vector<i8, allocator<i8>>, did_match = vector::<i8, allocator<i8>>::new());
        let mut num_elements: usize = 0;
        rt::scoped!(DummyMatchResultListener, dummy = DummyMatchResultListener::new());
        while ne_tree_const_iterator(elem_first, elem_last) {
            if listener.is_interested() {
                rt::object!(
                    string,
                    t = print_to_string_5::<pair<UseCounterFeature, i32>, UseCounterFeature, i32>(elem_first.deref())
                );
                element_printouts.push_back(t);
            }
            let mut irhs: usize = 0;
            while irhs != self.matchers.size() {
                did_match.push_back_move(MatcherBaseUseCounterFeature::match_and_explain(
                    &*self.matchers.index(irhs),
                    elem_first.deref(),
                    dummy.p().cast(),
                ) as i8);
                irhs = irhs.wrapping_add(1);
            }
            num_elements = num_elements.wrapping_add(1);
            elem_first.inc();
        }
        *ret.m() = MatchMatrix::new(num_elements, self.matchers.size());
        let _matrix = rt::guard(ret);
        let did_match_iter = __wrap_iter::from_ptr(did_match.begin_mut());
        let mut ilhs: usize = 0;
        while ilhs != num_elements {
            let mut irhs: usize = 0;
            while irhs != self.matchers.size() {
                ret.set_edge(ilhs, irhs, *did_match_iter.post_inc(0).deref() != 0);
                irhs = irhs.wrapping_add(1);
            }
            ilhs = ilhs.wrapping_add(1);
        }
        core::mem::forget(_matrix);
    }
}

impl UnorderedElementsAreMatcherImpl<Ptr<NodeUses>, Ptr<Node>> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE));
        self.matchers.destroy_2();
        self.base_unordered_elements_are_matcher_impl_base.destroy();
        MatcherInterface::<Ptr<NodeUses>>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        matcher_flags: UnorderedMatcherRequireFlags,
        first: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>,
        last: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>,
    ) {
        *self.p().cast::<MatcherInterface<Ptr<NodeUses>>>().m() = MatcherInterface::<Ptr<NodeUses>>::new_node_uses();
        self.m().base_unordered_elements_are_matcher_impl_base =
            UnorderedElementsAreMatcherImplBase::new(matcher_flags);
        self.m().vptr = Ptr::new(rt::table!(UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE));
        self.m().matchers = VectorNodeMatcher_2::new();
        while !eq_wrap_iter(first, last) {
            {
                rt::object!(
                    Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                    t = matcher_cast::<
                        Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                        Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
                        MatcherCastImplMatcher<Ptr<Ptr<Node>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
                        false,
                        (),
                        (),
                        0,
                    >(first.deref())
                );
                self.matchers.push_back_move_2(t);
            }
            first.inc();
        }
        for m in rt::each(self.matchers.begin_mut().__i, self.matchers.end_mut().__i) {
            self.base_unordered_elements_are_matcher_impl_base.matcher_describers().push_back_move(m.get_describer());
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, container: Ptr<NodeUses>, listener: Ptr<MatchResultListener>) -> bool {
        let stl_container = container;
        rt::scoped!(vector<string, allocator<string>>, element_printouts = vector::<string, allocator<string>>::new());
        rt::object!(MatchMatrix, mut matrix = self.analyze_elements(stl_container.begin(), stl_container.end(), element_printouts.p(), listener));
        self.base_unordered_elements_are_matcher_impl_base.verify_match_matrix(
            element_printouts.p(),
            matrix.p(),
            listener,
        ) && self.base_unordered_elements_are_matcher_impl_base.find_pairing(matrix.p(), listener)
    }

    #[inline]
    pub unsafe fn analyze_elements(
        &self,
        ret: Ptr<MatchMatrix>,
        elem_first: UsesConstIterator,
        elem_last: UsesConstIterator,
        element_printouts: Ptr<vector<string, allocator<string>>>,
        listener: Ptr<MatchResultListener>,
    ) {
        element_printouts.clear_2();
        rt::scoped!(vector<i8, allocator<i8>>, did_match = vector::<i8, allocator<i8>>::new());
        let mut num_elements: usize = 0;
        rt::scoped!(DummyMatchResultListener, dummy = DummyMatchResultListener::new());
        while elem_first.ne(elem_last) {
            if listener.is_interested() {
                let mut t = elem_first.deref();
                rt::object!(string, t_2 = print_to_string_ptr::<Node>(t.p()));
                element_printouts.push_back(t_2);
            }
            let mut irhs: usize = 0;
            while irhs != self.matchers.size() {
                did_match.push_back_move(
                    self.matchers.index(irhs).match_and_explain(Ptr::to(&mut elem_first.deref()), dummy.p().cast())
                        as i8,
                );
                irhs = irhs.wrapping_add(1);
            }
            num_elements = num_elements.wrapping_add(1);
            elem_first.inc();
        }
        *ret.m() = MatchMatrix::new(num_elements, self.matchers.size());
        let _matrix = rt::guard(ret);
        let did_match_iter = __wrap_iter::from_ptr(did_match.begin_mut());
        let mut ilhs: usize = 0;
        while ilhs != num_elements {
            let mut irhs: usize = 0;
            while irhs != self.matchers.size() {
                ret.set_edge(ilhs, irhs, *did_match_iter.post_inc(0).deref() != 0);
                irhs = irhs.wrapping_add(1);
            }
            ilhs = ilhs.wrapping_add(1);
        }
        core::mem::forget(_matrix);
    }
}

/// Implements unordered_elements_are, unordered_elements_are_array, is_subset_of, and
/// IsSupersetOf.
pub static UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_USE_COUNTER_FEATURE_VTABLE: rt::Const<(
    rt::VTable<UnorderedElementsAreMatcherImplVtable<pair<UseCounterFeature, i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnorderedElementsAreMatcherImplVtable::<pair<UseCounterFeature, i32>, MapI32UseCounterFeature> {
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

pub static UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(
    rt::VTable<UnorderedElementsAreMatcherImplVtable<Ptr<Node>, NodeUses>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UnorderedElementsAreMatcherImplVtable::<Ptr<Node>, NodeUses> {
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

impl UnorderedElementsAreMatcher<tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>> {
    #[inline]
    pub unsafe fn from_node(args: Ptr<tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>>) -> Self { Self { matchers: *args } }
}

impl ElementsAreMatcher<tuple<i32, i32, i32>> {
    #[inline]
    pub unsafe fn to_matcher_i32_vector(&self, ret: Ptr<MatcherI32Vector>) {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        matchers.reserve_2(3);
        transform_tuple_values::<tuple<i32, i32, i32>, i32, Matcher<Ptr<i32>, i32>>(
            rt::zeroed!(CastAndAppendTransform<Ptr<i32>>),
            self.matchers.p(),
            back_inserter(matchers.p()),
        );
        ret.construct(
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<Ptr<Vector<i32>>>>())
                    .cast::<ElementsAreMatcherImpl<Ptr<Vector<i32>>>>(),
                <ElementsAreMatcherImpl<Ptr<Vector<i32>>>>::new_i32_vector_matcher_2(
                    matchers.begin_mut(),
                    matchers.end_mut(),
                ),
            )
            .cast(),
        );
    }
}

/// Implements unordered_elements_are_array(), is_subset_of(), and IsSupersetOf().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreArrayMatcher {
    pub match_flags: UnorderedMatcherRequireFlags,
    pub matchers: VectorUseCounterFeature,
}

impl UnorderedElementsAreArrayMatcher {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { match_flags: other.match_flags, matchers: VectorUseCounterFeature::new_move(other.matchers.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.matchers.destroy(); }

    #[inline]
    pub unsafe fn new(
        match_flags: UnorderedMatcherRequireFlags,
        first: Ptr<pair<UseCounterFeature, i32>>,
        last: Ptr<pair<UseCounterFeature, i32>>,
    ) -> Self {
        Self { match_flags, matchers: VectorUseCounterFeature::with_first_first_3(first, last) }
    }

    #[inline]
    pub unsafe fn to_matcher(&self, ret: Ptr<Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>>) {
        ret.construct(
            ({
                let p = rt::operator_new(size_of::<UnorderedElementsAreMatcherImpl<Ptr<MapI32UseCounterFeature>>>())
                    .cast::<UnorderedElementsAreMatcherImpl<Ptr<MapI32UseCounterFeature>>>();
                p.construct(self.match_flags, self.matchers.begin(), self.matchers.end());
                p
            })
            .cast(),
        );
    }
}

impl rt::Destroy for UnorderedElementsAreArrayMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedElementsAreArrayMatcher) { UnorderedElementsAreArrayMatcher::destroy(&*this) }
}

impl ElementsAreArrayMatcher<i32> {
    #[inline]
    pub unsafe fn to_matcher_i32(&self, ret: Ptr<MatcherI32Span>) {
        ret.construct(
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<Ptr<span<i32>>>>())
                    .cast::<ElementsAreMatcherImpl<Ptr<span<i32>>>>(),
                <ElementsAreMatcherImpl<Ptr<span<i32>>>>::new_i32_span_ptr_2(
                    self.matchers.begin(),
                    self.matchers.end(),
                ),
            )
            .cast(),
        );
    }
}

#[inline]
pub unsafe fn elements_are_array(ret: Ptr<ElementsAreArrayMatcher<i32>>, array: Ptr<[i32; 3]>) {
    elements_are_array_ptr(ret, array.cast(), 3);
}

// unordered_elements_are_array(iterator_first, iterator_last)
// unordered_elements_are_array(pointer, count)
// unordered_elements_are_array(array)
// unordered_elements_are_array(container)
// unordered_elements_are_array({ e1, e2, ..., en })
//
// unordered_elements_are_array() verifies that a bijective mapping onto a
// collection of matchers exists.
//
// The matchers can be specified as an array, a pointer and count, a container,
// an initializer list, or an STL iterator range. In each of these cases, the
// underlying matchers can be either values or matchers.

#[inline]
pub unsafe fn unordered_elements_are_array_ptr(
    ret: Ptr<UnorderedElementsAreArrayMatcher>,
    first: Ptr<pair<UseCounterFeature, i32>>,
    last: Ptr<pair<UseCounterFeature, i32>>,
) {
    *ret.m() = UnorderedElementsAreArrayMatcher::new(UnorderedMatcherRequire::EXACT_MATCH, first, last);
}

#[inline]
pub unsafe fn unordered_elements_are_array(
    ret: Ptr<UnorderedElementsAreArrayMatcher>,
    xs: initializer_list<pair<UseCounterFeature, i32>>,
) {
    unordered_elements_are_array_ptr(ret, xs.begin(), xs.end());
}

/// Creates a matcher that matches an object whose given field matches
/// 'matcher'.  For example,
///   Field(&Foo::number, ge(5))
/// matches a Foo object x if and only if x.number >= 5.
#[inline]
pub unsafe fn field(ret: Ptr<PolymorphicMatcher<FieldMatcher>>, field: isize, matcher: EmbedderStackState) {
    rt::object!(
        Matcher<Ptr<EmbedderStackState>, EmbedderStackState>,
        t = matcher_cast::<
            Matcher<Ptr<EmbedderStackState>, EmbedderStackState>,
            EmbedderStackState,
            MatcherCastImpl<Ptr<EmbedderStackState>, EmbedderStackState>,
            true,
            (),
            (),
            0,
        >(matcher)
    );
    rt::scoped!(FieldMatcher, t_2 = FieldMatcher::new(field, t));
    make_polymorphic_matcher(ret, t_2.p());
}

// String matchers.

/// Matches a string equal to str.
pub unsafe fn str_eq(ret: Ptr<PolymorphicMatcher<StrEqualityMatcher>>, str_: Ptr<i8>) {
    make_polymorphic_matcher(
        ret,
        Ptr::to(
            &mut rt::scoped(StrEqualityMatcher::new(
                Ptr::to(&mut rt::scoped(string::with_value(str_, rt::zeroed!(allocator<i8>))).0),
                true,
                true,
            ))
            .0,
        ),
    );
}

/// Creates a matcher that matches any string, std::string, or C string
/// that contains the given substring.
pub unsafe fn has_substr_str(ret: Ptr<PolymorphicMatcher<HasSubstrMatcher>>, substring: Ptr<i8>) {
    make_polymorphic_matcher(
        ret,
        Ptr::to(
            &mut rt::scoped(HasSubstrMatcher::new(Ptr::to(
                &mut rt::scoped(string::with_value(substring, rt::zeroed!(allocator<i8>))).0,
            )))
            .0,
        ),
    );
}

pub unsafe fn has_substr_string(ret: Ptr<PolymorphicMatcher<HasSubstrMatcher>>, substring: Ptr<string>) {
    make_polymorphic_matcher(
        ret,
        Ptr::to(&mut rt::scoped(HasSubstrMatcher::new(Ptr::to(&mut rt::scoped(string::new_copy(substring)).0))).0),
    );
}

/// Matches a string that starts with 'prefix' (case-sensitive).
pub unsafe fn starts_with(ret: Ptr<PolymorphicMatcher<StartsWithMatcher>>, prefix: Ptr<[i8; 37]>) {
    make_polymorphic_matcher(
        ret,
        Ptr::to(
            &mut rt::scoped(StartsWithMatcher::new(Ptr::to(
                &mut rt::scoped(string::with_value(prefix.cast(), rt::zeroed!(allocator<i8>))).0,
            )))
            .0,
        ),
    );
}

// Matches an STL-style container or a native array that contains at
// least one element matching the given value or matcher.
//
// Examples:
//   ::std::set<int> page_ids;
//   page_ids.insert(3);
//   page_ids.insert(1);
//   EXPECT_THAT(page_ids, Contains(1));
//   EXPECT_THAT(page_ids, Contains(Gt(2)));
//   EXPECT_THAT(page_ids, not(Contains(4)));  // See below for times(0)
//
//   ::std::map<int, size_t> page_lengths;
//   page_lengths[1] = 100;
//   EXPECT_THAT(page_lengths,
//               Contains(::std::pair<const int, size_t>(1, 100)));
//
//   const char* user_ids[] = { "joe", "mike", "tom" };
//   EXPECT_THAT(user_ids, Contains(Eq(::std::string("tom"))));
//
// The matcher supports a modifier `times` that allows to check for arbitrary
// occurrences including testing for absence with times(0).
//
// Examples:
//   ::std::vector<int> ids;
//   ids.insert(1);
//   ids.insert(1);
//   ids.insert(3);
//   EXPECT_THAT(ids, Contains(1).times(2));      // 1 occurs 2 times
//   EXPECT_THAT(ids, Contains(2).times(0));      // 2 is not present
//   EXPECT_THAT(ids, Contains(3).times(ge(1)));  // 3 occurs at least once

#[inline]
pub unsafe fn contains(matcher: Ptr<Node>) -> ContainsMatcher { ContainsMatcher::new(matcher) }

pub unsafe fn elements_are() -> ElementsAreMatcher<tuple_0> { ElementsAreMatcher::new(make_tuple()) }

pub unsafe fn elements_are_i32_i32(
    matchers: i32,
    matchers_2: i32,
    matchers_3: i32,
    matchers_4: i32,
) -> ElementsAreMatcherI32 {
    ElementsAreMatcherI32::new(make_tuple_with_4_args_2(matchers, matchers_2, matchers_3, matchers_4))
}

pub unsafe fn elements_are_i32(
    matchers: i32,
    matchers_2: i32,
    matchers_3: i32,
) -> ElementsAreMatcher<tuple<i32, i32, i32>> {
    ElementsAreMatcher::new(make_tuple_with_3_args_2(matchers, matchers_2, matchers_3))
}

pub unsafe fn elements_are_ptrrtcvoid(matchers: Ptr<Ptr<rt::c_void>>) -> ElementsAreMatcher<tuple_1<Ptr<rt::c_void>>> {
    ElementsAreMatcher::new(make_tuple_ptrrtcvoid(matchers))
}

pub unsafe fn elements_are_with_5_matchers(
    matchers: Ptr<Node>,
    matchers_2: Ptr<Node>,
    matchers_3: Ptr<Node>,
    matchers_4: Ptr<Node>,
    matchers_5: Ptr<Node>,
) -> ElementsAreMatcher<TupleNode> {
    ElementsAreMatcher::new_2(Ptr::to(&mut make_tuple_node(matchers, matchers_2, matchers_3, matchers_4, matchers_5)))
}

pub unsafe fn elements_are_with_4_matchers(
    matchers: Ptr<Node>,
    matchers_2: Ptr<Node>,
    matchers_3: Ptr<Node>,
    matchers_4: Ptr<Node>,
) -> ElementsAreMatcherNode {
    ElementsAreMatcherNode::new_2(Ptr::to(&mut make_tuple_with_4_args_2(matchers, matchers_2, matchers_3, matchers_4)))
}

pub unsafe fn elements_are_with_3_matchers(
    matchers: Ptr<Node>,
    matchers_2: Ptr<Node>,
    matchers_3: Ptr<Node>,
) -> ElementsAreMatcher<tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>> {
    ElementsAreMatcher::new_2(Ptr::to(&mut make_tuple_with_3_args_2(matchers, matchers_2, matchers_3)))
}

pub unsafe fn unordered_elements_are_with_3_matchers(
    matchers: Ptr<Node>,
    matchers_2: Ptr<Node>,
    matchers_3: Ptr<Node>,
) -> UnorderedElementsAreMatcher<tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>> {
    UnorderedElementsAreMatcher::<tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>>::from_node(Ptr::to(
        &mut make_tuple_with_3_args_2(matchers, matchers_2, matchers_3),
    ))
}

pub unsafe fn unordered_elements_are_with_2_matchers(
    matchers: Ptr<Node>,
    matchers_2: Ptr<Node>,
) -> UnorderedElementsAreMatcher<tuple_2<Ptr<Node>, Ptr<Node>>> {
    UnorderedElementsAreMatcher::new(make_tuple_with_2_args_3::<_, tuple_2<Ptr<Node>, Ptr<Node>>>(matchers, matchers_2))
}

pub unsafe fn unordered_elements_are_with_matcher(
    matchers: Ptr<Node>,
) -> UnorderedElementsAreMatcher<tuple_1<Ptr<Node>>> {
    UnorderedElementsAreMatcher::new(make_tuple_with_arg_2::<_, tuple_1<Ptr<Node>>>(matchers))
}

/// Define variadic matcher versions.
pub unsafe fn all_of(
    ret: Ptr<VariadicMatcherAllOfMatcherImpl>,
    matchers: Ptr<Matcher<Ptr<Node>>>,
    matchers_2: Ptr<Matcher<Ptr<Node>>>,
) {
    *ret.m() = VariadicMatcherAllOfMatcherImpl::new(matchers, matchers_2);
}

pub unsafe fn any_of_ends_with_matcher(
    ret: Ptr<VariadicMatcher<TupleStringEndsWithMatcher>>,
    matchers: Ptr<PolymorphicMatcher<EndsWithMatcher>>,
    matchers_2: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
    matchers_3: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
    matchers_4: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
) {
    ret.construct(matchers, matchers_2, matchers_3, matchers_4);
}

pub unsafe fn any_of_has_substr_matcher(
    ret: Ptr<VariadicMatcher<TupleStringHasSubstrMatcher>>,
    matchers: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
    matchers_2: Ptr<PolymorphicMatcher<HasSubstrMatcher>>,
) {
    *ret.m() = VariadicMatcher::new(matchers, matchers_2);
}
