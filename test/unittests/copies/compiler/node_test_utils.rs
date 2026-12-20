// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-test-utils.cc

use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::string;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpEqualToHandle, OpHash, OpHashF32, OpHashF64, OpHashHandle, op_parameter,
};
use crate::src::handles::handles::Handle;
use crate::src::objects::heap_object::HeapObject;
use crate::test_::unittests::compiler::node_test_utils::{
    IsConstantMatcher, IsConstantMatcherVtable, TestNodeMatcher, print_match_and_explain,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherBase, MatcherDescriberInterface,
};

impl IsConstantMatcher<f64> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<f64>>::destroy(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<f64>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<f64>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(IS_CONSTANT_MATCHER_F64_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<f64>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<f64>(
                op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node)),
                &rt::scoped(string::with_s(c"value".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcher<f32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<f32>>::destroy(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<f32>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<f32>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(IS_CONSTANT_MATCHER_F32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<f32>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<f32>(
                op_parameter::<f32, OpEqualToF32, OpHashF32>(Node::op(node)),
                &rt::scoped(string::with_s(c"value".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcher<i32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<i32>>::destroy(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<i32>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<i32>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(IS_CONSTANT_MATCHER_I32_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<i32>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<i32>(
                op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)),
                &rt::scoped(string::with_s(c"value".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcher<isize> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<isize>>::destroy(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<isize>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<isize>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(IS_CONSTANT_MATCHER_ISIZE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<isize>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<isize>(
                op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(node)),
                &rt::scoped(string::with_s(c"value".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcher<ExternalReference> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<ExternalReference>>::destroy(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<ExternalReference>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<ExternalReference>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(IS_CONSTANT_MATCHER_EXTERNAL_REFERENCE_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<ExternalReference>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<ExternalReference>(
                op_parameter::<ExternalReference, OpEqualTo<ExternalReference>, OpHash<ExternalReference>>(Node::op(
                    node,
                )),
                &rt::scoped(string::with_s(c"value".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcher<Handle<HeapObject>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<Handle<HeapObject>>>::destroy(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<Handle<HeapObject>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<Handle<HeapObject>>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) = rt::table!(IS_CONSTANT_MATCHER_HEAP_OBJECT_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<Handle<HeapObject>>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<Handle<HeapObject>>(
                op_parameter::<Handle<HeapObject>, OpEqualToHandle<Handle<HeapObject>>, OpHashHandle<Handle<HeapObject>>>(
                    Node::op(node),
                ),
                &rt::scoped(string::with_s(c"value".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

pub static IS_CONSTANT_MATCHER_F64_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcherVtable::<f64> {
            destroy: IsConstantMatcher::<f64>::destroy,
            delete: |p0| unsafe {
                IsConstantMatcher::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsConstantMatcher::<f64>::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsConstantMatcher::<f64>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_F32_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcherVtable::<f32> {
            destroy: IsConstantMatcher::<f32>::destroy,
            delete: |p0| unsafe {
                IsConstantMatcher::<f32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsConstantMatcher::<f32>::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsConstantMatcher::<f32>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_I32_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcherVtable::<i32> {
            destroy: IsConstantMatcher::<i32>::destroy,
            delete: |p0| unsafe {
                IsConstantMatcher::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsConstantMatcher::<i32>::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsConstantMatcher::<i32>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_ISIZE_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcherVtable::<isize> {
            destroy: IsConstantMatcher::<isize>::destroy,
            delete: |p0| unsafe {
                IsConstantMatcher::<isize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsConstantMatcher::<isize>::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsConstantMatcher::<isize>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_EXTERNAL_REFERENCE_VTABLE: rt::Const<(
    rt::VTable<IsConstantMatcherVtable<ExternalReference>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsConstantMatcherVtable::<ExternalReference> {
        destroy: IsConstantMatcher::<ExternalReference>::destroy,
        delete: |p0| unsafe {
            IsConstantMatcher::<ExternalReference>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsConstantMatcher::<ExternalReference>::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsConstantMatcher::<ExternalReference>::match_and_explain,
        _of: std::marker::PhantomData,
    },
},));

pub static IS_CONSTANT_MATCHER_HEAP_OBJECT_VTABLE: rt::Const<(
    rt::VTable<IsConstantMatcherVtable<Handle<HeapObject>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsConstantMatcherVtable::<Handle<HeapObject>> {
        destroy: IsConstantMatcher::<Handle<HeapObject>>::destroy,
        delete: |p0| unsafe {
            IsConstantMatcher::<Handle<HeapObject>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsConstantMatcher::<Handle<HeapObject>>::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsConstantMatcher::<Handle<HeapObject>>::match_and_explain,
        _of: std::marker::PhantomData,
    },
},));
