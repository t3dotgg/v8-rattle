// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-test-utils.cc

use std::marker::PhantomData;
use std::ptr;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpEqualToHandle, OpHash, OpHashF32, OpHashF64, OpHashHandle,
};
use crate::src::handles::handles::Handle_2;
use crate::src::objects::heap_object::HeapObject;
use crate::test_::unittests::compiler::node_test_utils::{IsConstantMatcher, IsConstantMatcherVtable, TestNodeMatcher};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, MatcherDescriberInterface};
use rt::{Place as _, Ptr, Text as _};

impl IsConstantMatcher<f64> {
    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: Ptr<Matcher<f64>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<f64>>::new_copy(value_matcher),
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CONSTANT_MATCHER_F64_VTABLE));
        this
    }
}

impl IsConstantMatcher<f32> {
    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: Ptr<Matcher<f32>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<f32>>::new_copy(value_matcher),
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CONSTANT_MATCHER_F32_VTABLE));
        this
    }
}

impl IsConstantMatcher<i32> {
    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: Ptr<Matcher<i32>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<i32>>::new_copy(value_matcher),
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CONSTANT_MATCHER_I32_VTABLE));
        this
    }
}

impl IsConstantMatcher<isize> {
    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: Ptr<Matcher<isize>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<isize>>::new_copy(value_matcher),
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CONSTANT_MATCHER_ISIZE_VTABLE));
        this
    }
}

impl IsConstantMatcher<ExternalReference> {
    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: Ptr<Matcher<ExternalReference>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<ExternalReference>>::new_copy(value_matcher),
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CONSTANT_MATCHER_EXTERNAL_REFERENCE_VTABLE));
        this
    }
}

impl IsConstantMatcher<Handle_2<HeapObject>> {
    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: Ptr<Matcher<Handle_2<HeapObject>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<Handle_2<HeapObject>>>::new_copy(value_matcher),
            _of: PhantomData,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CONSTANT_MATCHER_HEAP_OBJECT_VTABLE));
        this
    }
}

pub static IS_CONSTANT_MATCHER_F64_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsConstantMatcherVtable::<f64> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe {
                (*p0).match_and_explain::<OpEqualToF64, OpHashF64>(Ptr::new(p1), Ptr::new(p2))
            },
            _of: PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_F32_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsConstantMatcherVtable::<f32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe {
                (*p0).match_and_explain::<OpEqualToF32, OpHashF32>(Ptr::new(p1), Ptr::new(p2))
            },
            _of: PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_I32_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsConstantMatcherVtable::<i32> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe {
                (*p0).match_and_explain::<OpEqualTo<i32>, OpHash<i32>>(Ptr::new(p1), Ptr::new(p2))
            },
            _of: PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_ISIZE_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsConstantMatcherVtable::<isize> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe {
                (*p0).match_and_explain::<OpEqualTo<isize>, OpHash<isize>>(Ptr::new(p1), Ptr::new(p2))
            },
            _of: PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_EXTERNAL_REFERENCE_VTABLE: rt::Const<(
    rt::VTable<IsConstantMatcherVtable<ExternalReference>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsConstantMatcherVtable::<ExternalReference> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe {
            (*p0).match_and_explain::<OpEqualTo<ExternalReference>, OpHash<ExternalReference>>(
                Ptr::new(p1),
                Ptr::new(p2),
            )
        },
        _of: PhantomData,
    },
},));

pub static IS_CONSTANT_MATCHER_HEAP_OBJECT_VTABLE: rt::Const<(
    rt::VTable<IsConstantMatcherVtable<Handle_2<HeapObject>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsConstantMatcherVtable::<Handle_2<HeapObject>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe {
            (*p0).match_and_explain::<OpEqualToHandle<Handle_2<HeapObject>>, OpHashHandle<Handle_2<HeapObject>>>(
                Ptr::new(p1),
                Ptr::new(p2),
            )
        },
        _of: PhantomData,
    },
},));
