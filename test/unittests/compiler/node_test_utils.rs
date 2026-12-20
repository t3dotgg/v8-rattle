// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-test-utils.cc, test/unittests/compiler/node-test-utils.h

use crate::lib::memory::allocator;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_ostringstream;
use crate::lib::string::{CharTraitsI8, basic_string, eq_str};
use crate::lib::vector::VectorNodePtrMatcherAllocator;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::compiler::common_operator::{
    IfValueParameters, call_descriptor_of, if_value_parameters_of, loop_exit_value_representation_of,
    parameter_index_of, phi_representation_of, select_parameters_of,
};
use crate::src::compiler::js_operator::{ContextAccess, context_access_of};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::{
    StackSlotRepresentation, StoreRepresentation, load_representation_of, stack_slot_representation_of,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{
    OpEqualTo, OpEqualToF32, OpEqualToF64, OpEqualToHandle, OpHash, OpHashF32, OpHashF64, OpHashHandle, op_parameter,
};
use crate::src::compiler::simplified_operator::{
    ElementAccess, FieldAccess, NumberOperationHint, ObjectAccess, element_access_of, field_access_of,
    number_operation_hint_of, object_access_of,
};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, StringMatchResultListener, __STATIC,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatchResultListener, Matcher, MatcherBase, MatcherDescriberInterface, MatcherInterfaceVtable, Shl, make_matcher,
};

/// Helpers
#[inline]
pub unsafe fn is_int_ptr_constant(ret: *mut Matcher<*mut Node>, value: isize) {
    {
        rt::temp!(t, Matcher<isize>);
        rt::temp!(t_2, Matcher<i32>);
        if SYSTEM_POINTER_SIZE == 8 {
            <Matcher<isize>>::construct_from_value(t.p(), value);
            is_int64_constant(ret, t.live());
        } else {
            <Matcher<i32>>::construct_from_value(t_2.p(), value as i32);
            is_int32_constant(ret, t_2.live());
        }
    }
}

#[inline]
pub unsafe fn is_int_ptr_add(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    if SYSTEM_POINTER_SIZE == 8 {
        is_int64_add(ret, lhs_matcher, rhs_matcher);
    } else {
        is_int32_add(ret, lhs_matcher, rhs_matcher);
    }
}

#[inline]
pub unsafe fn is_word_shl(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    if SYSTEM_POINTER_SIZE == 8 {
        is_word64_shl(ret, lhs_matcher, rhs_matcher);
    } else {
        is_word32_shl(ret, lhs_matcher, rhs_matcher);
    }
}

#[inline]
pub unsafe fn is_change_int32_to_int_ptr(ret: *mut Matcher<*mut Node>, matcher: *const Matcher<*mut Node>) {
    if SYSTEM_POINTER_SIZE == 8 {
        is_change_int32_to_int64(ret, matcher);
    } else {
        *ret = <Matcher<*mut Node>>::new_copy(matcher);
    }
}

#[inline]
pub unsafe fn is_change_uint32_to_word(ret: *mut Matcher<*mut Node>, matcher: *const Matcher<*mut Node>) {
    if SYSTEM_POINTER_SIZE == 8 {
        is_change_uint32_to_uint64(ret, matcher);
    } else {
        *ret = <Matcher<*mut Node>>::new_copy(matcher);
    }
}

pub unsafe fn eq(lhs: *const DirectHandle<HeapObject>, rhs: *const DirectHandle<HeapObject>) -> bool {
    (*lhs).is_identical_to_direct_handle::<HeapObject>(*rhs)
}

pub unsafe fn print_match_and_explain<T: Copy>(
    value: *const T,
    value_name: *const basic_string<i8>,
    value_matcher: *const Matcher<T>,
    listener: *mut MatchResultListener,
) -> bool
where
    MatchResultListener: Shl<T>,
{
    rt::object!(value_listener = StringMatchResultListener::construct());
    if !<MatcherBase<T>>::match_and_explain(
        value_matcher as *const MatcherBase<T>,
        value,
        value_listener as *mut MatchResultListener,
    ) {
        MatchResultListener::shl_i8::<15>(
            <MatchResultListener as Shl<T>>::shl(
                MatchResultListener::shl_i8::<2>(
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b"whose \0")),
                        value_name,
                    ),
                    rt::literal(b" \0"),
                ),
                value,
            ),
            rt::literal(b" doesn't match\0"),
        );
        if {
            rt::temp!(t, basic_string<i8>);
            StringMatchResultListener::str(t.p(), value_listener);
            !eq_str(t.live(), rt::EMPTY.as_ptr())
        } {
            {
                rt::temp!(t, basic_string<i8>);
                MatchResultListener::shl_string(MatchResultListener::shl_i8::<3>(listener, rt::literal(b", \0")), {
                    StringMatchResultListener::str(t.p(), value_listener);
                    t.live()
                });
            }
        }
        return false;
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNodeMatcher {
    pub base: MatcherInterfaceVtable<*mut Node>,
    pub opcode: IrOpcodeValue,
}

impl TestNodeMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*mut Node>::destroy(this as *mut MatcherInterfaceVtable<*mut Node>);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue) -> Self {
        let mut this = Self { base: MatcherInterfaceVtable::<*mut Node>::new(), opcode };
        this.base.base.vptr = &raw const TEST_NODE_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(print_str(print_str(os, c"is a ".as_ptr()), IrOpcode::mnemonic((*this).opcode)), c" node".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        if node.is_null() {
            MatchResultListener::shl_i8::<14>(listener, rt::literal(b"which is NULL\0"));
            return false;
        }
        if Node::opcode(node) != (*this).opcode {
            MatchResultListener::shl_2::<*const i8, CharTraitsI8>(
                MatchResultListener::shl_i8::<23>(
                    MatchResultListener::shl_2::<*const i8, CharTraitsI8>(
                        MatchResultListener::shl_i8::<17>(listener, rt::literal(b"whose opcode is \0")),
                        &IrOpcode::mnemonic(Node::opcode(node)),
                    ),
                    rt::literal(b" but should have been \0"),
                ),
                &IrOpcode::mnemonic((*this).opcode),
            );
            return false;
        }
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNodeMatcherVtable {
    pub destroy: unsafe fn(*mut TestNodeMatcher),
    pub delete: unsafe fn(*mut TestNodeMatcher),
    pub describe_to: unsafe fn(*const TestNodeMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const TestNodeMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const TestNodeMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static TEST_NODE_MATCHER_VTABLE: rt::Const<(rt::VTable<TestNodeMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestNodeMatcherVtable {
        destroy: TestNodeMatcher::destroy,
        delete: |p0| unsafe {
            TestNodeMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: TestNodeMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: TestNodeMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBranchMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsBranchMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(value_matcher: *const Matcher<*mut Node>, control_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Branch),
            value_matcher: <Matcher<*mut Node>>::new_copy(value_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_BRANCH_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBranchMatcherVtable {
    pub destroy: unsafe fn(*mut IsBranchMatcher),
    pub delete: unsafe fn(*mut IsBranchMatcher),
    pub describe_to: unsafe fn(*const IsBranchMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsBranchMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsBranchMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_BRANCH_MATCHER_VTABLE: rt::Const<(rt::VTable<IsBranchMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsBranchMatcherVtable {
        destroy: IsBranchMatcher::destroy,
        delete: |p0| unsafe {
            IsBranchMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsBranchMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsBranchMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoopExitValueMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineRepresentation>,
    pub value_matcher: Matcher<*mut Node>,
}

impl IsLoopExitValueMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        <Matcher<MachineRepresentation>>::destroy_machine_representation(&raw mut (*this).rep_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        rep_matcher: *const Matcher<MachineRepresentation>,
        value_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::LoopExitValue),
            rep_matcher: <Matcher<MachineRepresentation>>::new_copy(rep_matcher),
            value_matcher: <Matcher<*mut Node>>::new_copy(value_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_LOOP_EXIT_VALUE_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c") whose rep (".as_ptr());
        <MatcherBase<MachineRepresentation>>::describe_to(&raw const (*this).rep_matcher.base, os);
        print_str(os, c" and value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<MachineRepresentation>(
                &loop_exit_value_representation_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"representation".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).rep_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoopExitValueMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoopExitValueMatcher),
    pub delete: unsafe fn(*mut IsLoopExitValueMatcher),
    pub describe_to: unsafe fn(*const IsLoopExitValueMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsLoopExitValueMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsLoopExitValueMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_LOOP_EXIT_VALUE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoopExitValueMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoopExitValueMatcherVtable {
            destroy: IsLoopExitValueMatcher::destroy,
            delete: |p0| unsafe {
                IsLoopExitValueMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsLoopExitValueMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsLoopExitValueMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSwitchMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsSwitchMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(value_matcher: *const Matcher<*mut Node>, control_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Switch),
            value_matcher: <Matcher<*mut Node>>::new_copy(value_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_SWITCH_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSwitchMatcherVtable {
    pub destroy: unsafe fn(*mut IsSwitchMatcher),
    pub delete: unsafe fn(*mut IsSwitchMatcher),
    pub describe_to: unsafe fn(*const IsSwitchMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsSwitchMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsSwitchMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_SWITCH_MATCHER_VTABLE: rt::Const<(rt::VTable<IsSwitchMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsSwitchMatcherVtable {
        destroy: IsSwitchMatcher::destroy,
        delete: |p0| unsafe {
            IsSwitchMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsSwitchMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsSwitchMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsIfValueMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<IfValueParameters>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsIfValueMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<IfValueParameters>>::destroy_if_value_parameters(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: *const Matcher<IfValueParameters>,
        control_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::IfValue),
            value_matcher: <Matcher<IfValueParameters>>::new_copy(value_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_IF_VALUE_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<IfValueParameters>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<IfValueParameters>(
                if_value_parameters_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsIfValueMatcherVtable {
    pub destroy: unsafe fn(*mut IsIfValueMatcher),
    pub delete: unsafe fn(*mut IsIfValueMatcher),
    pub describe_to: unsafe fn(*const IsIfValueMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsIfValueMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsIfValueMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_IF_VALUE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsIfValueMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsIfValueMatcherVtable {
            destroy: IsIfValueMatcher::destroy,
            delete: |p0| unsafe {
                IsIfValueMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsIfValueMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsIfValueMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl1Matcher {
    pub base: TestNodeMatcher,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsControl1Matcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, control_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_CONTROL1_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl1MatcherVtable {
    pub destroy: unsafe fn(*mut IsControl1Matcher),
    pub delete: unsafe fn(*mut IsControl1Matcher),
    pub describe_to: unsafe fn(*const IsControl1Matcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsControl1Matcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsControl1Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_CONTROL1_MATCHER_VTABLE: rt::Const<(rt::VTable<IsControl1MatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsControl1MatcherVtable {
            destroy: IsControl1Matcher::destroy,
            delete: |p0| unsafe {
                IsControl1Matcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsControl1Matcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsControl1Matcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl2Matcher {
    pub base: TestNodeMatcher,
    pub control0_matcher: Matcher<*mut Node>,
    pub control1_matcher: Matcher<*mut Node>,
}

impl IsControl2Matcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control1_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control0_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        control0_matcher: *const Matcher<*mut Node>,
        control1_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            control0_matcher: <Matcher<*mut Node>>::new_copy(control0_matcher),
            control1_matcher: <Matcher<*mut Node>>::new_copy(control1_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_CONTROL2_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose control0 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control0_matcher.base, os);
        print_str(os, c") and control1 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control1_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"control0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).control0_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"control1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control1_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl2MatcherVtable {
    pub destroy: unsafe fn(*mut IsControl2Matcher),
    pub delete: unsafe fn(*mut IsControl2Matcher),
    pub describe_to: unsafe fn(*const IsControl2Matcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsControl2Matcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsControl2Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_CONTROL2_MATCHER_VTABLE: rt::Const<(rt::VTable<IsControl2MatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsControl2MatcherVtable {
            destroy: IsControl2Matcher::destroy,
            delete: |p0| unsafe {
                IsControl2Matcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsControl2Matcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsControl2Matcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl3Matcher {
    pub base: TestNodeMatcher,
    pub control0_matcher: Matcher<*mut Node>,
    pub control1_matcher: Matcher<*mut Node>,
    pub control2_matcher: Matcher<*mut Node>,
}

impl IsControl3Matcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control2_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control1_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control0_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        control0_matcher: *const Matcher<*mut Node>,
        control1_matcher: *const Matcher<*mut Node>,
        control2_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            control0_matcher: <Matcher<*mut Node>>::new_copy(control0_matcher),
            control1_matcher: <Matcher<*mut Node>>::new_copy(control1_matcher),
            control2_matcher: <Matcher<*mut Node>>::new_copy(control2_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_CONTROL3_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose control0 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control0_matcher.base, os);
        print_str(os, c") and control1 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control1_matcher.base, os);
        print_str(os, c") and control2 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control2_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"control0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).control0_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"control1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control1_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 2),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"control2".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).control2_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl3MatcherVtable {
    pub destroy: unsafe fn(*mut IsControl3Matcher),
    pub delete: unsafe fn(*mut IsControl3Matcher),
    pub describe_to: unsafe fn(*const IsControl3Matcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsControl3Matcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsControl3Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_CONTROL3_MATCHER_VTABLE: rt::Const<(rt::VTable<IsControl3MatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsControl3MatcherVtable {
            destroy: IsControl3Matcher::destroy,
            delete: |p0| unsafe {
                IsControl3Matcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsControl3Matcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsControl3Matcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBeginRegionMatcher {
    pub base: TestNodeMatcher,
    pub effect_matcher: Matcher<*mut Node>,
}

impl IsBeginRegionMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(effect_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::BeginRegion),
            effect_matcher: <Matcher<*mut Node>>::new_copy(effect_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_BEGIN_REGION_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBeginRegionMatcherVtable {
    pub destroy: unsafe fn(*mut IsBeginRegionMatcher),
    pub delete: unsafe fn(*mut IsBeginRegionMatcher),
    pub describe_to: unsafe fn(*const IsBeginRegionMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsBeginRegionMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsBeginRegionMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_BEGIN_REGION_MATCHER_VTABLE: rt::Const<(rt::VTable<IsBeginRegionMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsBeginRegionMatcherVtable {
            destroy: IsBeginRegionMatcher::destroy,
            delete: |p0| unsafe {
                IsBeginRegionMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsBeginRegionMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsBeginRegionMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFinishRegionMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
}

impl IsFinishRegionMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(value_matcher: *const Matcher<*mut Node>, effect_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::FinishRegion),
            value_matcher: <Matcher<*mut Node>>::new_copy(value_matcher),
            effect_matcher: <Matcher<*mut Node>>::new_copy(effect_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_FINISH_REGION_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c") and effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFinishRegionMatcherVtable {
    pub destroy: unsafe fn(*mut IsFinishRegionMatcher),
    pub delete: unsafe fn(*mut IsFinishRegionMatcher),
    pub describe_to: unsafe fn(*const IsFinishRegionMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsFinishRegionMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsFinishRegionMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_FINISH_REGION_MATCHER_VTABLE: rt::Const<(rt::VTable<IsFinishRegionMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsFinishRegionMatcherVtable {
            destroy: IsFinishRegionMatcher::destroy,
            delete: |p0| unsafe {
                IsFinishRegionMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsFinishRegionMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsFinishRegionMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsReturnMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<*mut Node>,
    pub value2_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
    pub has_second_return_value: bool,
}

impl IsReturnMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value2_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        value_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::Return);
        *(this as *mut *const rt::Table) = &raw const IS_RETURN_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).value_matcher = <Matcher<*mut Node>>::new_copy(value_matcher);
        <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
            &raw mut (*this).value2_matcher,
            __STATIC.p(),
        );
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
        (*this).has_second_return_value = false;
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: *const Matcher<*mut Node>,
        value2_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Return),
            value_matcher: <Matcher<*mut Node>>::new_copy(value_matcher),
            value2_matcher: <Matcher<*mut Node>>::new_copy(value2_matcher),
            effect_matcher: <Matcher<*mut Node>>::new_copy(effect_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
            has_second_return_value: true,
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_RETURN_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        if (*this).has_second_return_value {
            print_str(os, c") and second value (".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value2_matcher.base, os);
        }
        print_str(os, c") and effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
            && (!(*this).has_second_return_value
                || print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 2),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"value2".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).value2_matcher,
                    listener,
                ))
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsReturnMatcherVtable {
    pub destroy: unsafe fn(*mut IsReturnMatcher),
    pub delete: unsafe fn(*mut IsReturnMatcher),
    pub describe_to: unsafe fn(*const IsReturnMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsReturnMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsReturnMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_RETURN_MATCHER_VTABLE: rt::Const<(rt::VTable<IsReturnMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsReturnMatcherVtable {
        destroy: IsReturnMatcher::destroy,
        delete: |p0| unsafe {
            IsReturnMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsReturnMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsReturnMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTerminateMatcher {
    pub base: TestNodeMatcher,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsTerminateMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(effect_matcher: *const Matcher<*mut Node>, control_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Terminate),
            effect_matcher: <Matcher<*mut Node>>::new_copy(effect_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_TERMINATE_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTerminateMatcherVtable {
    pub destroy: unsafe fn(*mut IsTerminateMatcher),
    pub delete: unsafe fn(*mut IsTerminateMatcher),
    pub describe_to: unsafe fn(*const IsTerminateMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsTerminateMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsTerminateMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_TERMINATE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsTerminateMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsTerminateMatcherVtable {
            destroy: IsTerminateMatcher::destroy,
            delete: |p0| unsafe {
                IsTerminateMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsTerminateMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsTerminateMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTypeGuardMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsTypeGuardMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(value_matcher: *const Matcher<*mut Node>, control_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::TypeGuard),
            value_matcher: <Matcher<*mut Node>>::new_copy(value_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_TYPE_GUARD_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTypeGuardMatcherVtable {
    pub destroy: unsafe fn(*mut IsTypeGuardMatcher),
    pub delete: unsafe fn(*mut IsTypeGuardMatcher),
    pub describe_to: unsafe fn(*const IsTypeGuardMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsTypeGuardMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsTypeGuardMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_TYPE_GUARD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsTypeGuardMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsTypeGuardMatcherVtable {
            destroy: IsTypeGuardMatcher::destroy,
            delete: |p0| unsafe {
                IsTypeGuardMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsTypeGuardMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsTypeGuardMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsConstantMatcherVtable<T> {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<T>,
    pub _of: std::marker::PhantomData<T>,
}

impl IsConstantMatcherVtable<f64> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<f64>>::destroy_f64(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<f64>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<f64>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_CONSTANT_MATCHER_F64_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<f64>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<f64>(
                op_parameter::<f64, OpEqualToF64, OpHashF64>(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcherVtable<f32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<f32>>::destroy_f32(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<f32>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<f32>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_CONSTANT_MATCHER_F32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<f32>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<f32>(
                op_parameter::<f32, OpEqualToF32, OpHashF32>(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcherVtable<i32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<i32>>::destroy_i32(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<i32>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<i32>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_CONSTANT_MATCHER_I32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<i32>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<i32>(
                op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcherVtable<isize> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<isize>>::destroy_isize(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<isize>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<isize>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_CONSTANT_MATCHER_ISIZE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<isize>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<isize>(
                op_parameter::<isize, OpEqualTo<isize>, OpHash<isize>>(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcherVtable<ExternalReference> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<ExternalReference>>::destroy_external_reference(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<ExternalReference>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<ExternalReference>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_CONSTANT_MATCHER_EXTERNAL_REFERENCE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<ExternalReference>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<ExternalReference>(
                op_parameter::<ExternalReference, OpEqualTo<ExternalReference>, OpHash<ExternalReference>>(Node::op(
                    node,
                )),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

impl IsConstantMatcherVtable<Handle<HeapObject>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<Handle<HeapObject>>>::destroy_heap_object(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<Handle<HeapObject>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            value_matcher: <Matcher<Handle<HeapObject>>>::new_copy(value_matcher),
            _of: std::marker::PhantomData,
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_CONSTANT_MATCHER_HEAP_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<Handle<HeapObject>>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<Handle<HeapObject>>(
                op_parameter::<Handle<HeapObject>, OpEqualToHandle<Handle<HeapObject>>, OpHashHandle<Handle<HeapObject>>>(
                    Node::op(node),
                ),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsConstantMatcherVtable_2<T> {
    pub destroy: unsafe fn(*mut IsConstantMatcherVtable<T>),
    pub delete: unsafe fn(*mut IsConstantMatcherVtable<T>),
    pub describe_to: unsafe fn(*const IsConstantMatcherVtable<T>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsConstantMatcherVtable<T>, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsConstantMatcherVtable<T>, *mut Node, *mut MatchResultListener) -> bool,
    pub _of: std::marker::PhantomData<T>,
}

pub static IS_CONSTANT_MATCHER_F64_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable_2<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcherVtable_2::<f64> {
            destroy: IsConstantMatcherVtable::<f64>::destroy,
            delete: |p0| unsafe {
                IsConstantMatcherVtable::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsConstantMatcherVtable::<f64>::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsConstantMatcherVtable::<f64>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_F32_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable_2<f32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcherVtable_2::<f32> {
            destroy: IsConstantMatcherVtable::<f32>::destroy,
            delete: |p0| unsafe {
                IsConstantMatcherVtable::<f32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsConstantMatcherVtable::<f32>::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsConstantMatcherVtable::<f32>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_I32_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable_2<i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcherVtable_2::<i32> {
            destroy: IsConstantMatcherVtable::<i32>::destroy,
            delete: |p0| unsafe {
                IsConstantMatcherVtable::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsConstantMatcherVtable::<i32>::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsConstantMatcherVtable::<i32>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_ISIZE_VTABLE: rt::Const<(rt::VTable<IsConstantMatcherVtable_2<isize>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsConstantMatcherVtable_2::<isize> {
            destroy: IsConstantMatcherVtable::<isize>::destroy,
            delete: |p0| unsafe {
                IsConstantMatcherVtable::<isize>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsConstantMatcherVtable::<isize>::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsConstantMatcherVtable::<isize>::match_and_explain,
            _of: std::marker::PhantomData,
        },
    },));

pub static IS_CONSTANT_MATCHER_EXTERNAL_REFERENCE_VTABLE: rt::Const<(
    rt::VTable<IsConstantMatcherVtable_2<ExternalReference>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsConstantMatcherVtable_2::<ExternalReference> {
        destroy: IsConstantMatcherVtable::<ExternalReference>::destroy,
        delete: |p0| unsafe {
            IsConstantMatcherVtable::<ExternalReference>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsConstantMatcherVtable::<ExternalReference>::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsConstantMatcherVtable::<ExternalReference>::match_and_explain,
        _of: std::marker::PhantomData,
    },
},));

pub static IS_CONSTANT_MATCHER_HEAP_OBJECT_VTABLE: rt::Const<(
    rt::VTable<IsConstantMatcherVtable_2<Handle<HeapObject>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsConstantMatcherVtable_2::<Handle<HeapObject>> {
        destroy: IsConstantMatcherVtable::<Handle<HeapObject>>::destroy,
        delete: |p0| unsafe {
            IsConstantMatcherVtable::<Handle<HeapObject>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsConstantMatcherVtable::<Handle<HeapObject>>::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsConstantMatcherVtable::<Handle<HeapObject>>::match_and_explain,
        _of: std::marker::PhantomData,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFloat64ConstantMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<f64>,
}

impl IsFloat64ConstantMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<f64>>::destroy_f64(&raw mut (*this).value_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: *const Matcher<f64>) -> Self {
        let mut this =
            Self { base: TestNodeMatcher::new(opcode), value_matcher: <Matcher<f64>>::new_copy(value_matcher) };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_FLOAT64_CONSTANT_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose value (".as_ptr());
        <MatcherBase<f64>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<f64>(
                &Float64::get_scalar(op_parameter::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(Node::op(node))),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFloat64ConstantMatcherVtable {
    pub destroy: unsafe fn(*mut IsFloat64ConstantMatcher),
    pub delete: unsafe fn(*mut IsFloat64ConstantMatcher),
    pub describe_to: unsafe fn(*const IsFloat64ConstantMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsFloat64ConstantMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsFloat64ConstantMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_FLOAT64_CONSTANT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsFloat64ConstantMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsFloat64ConstantMatcherVtable {
            destroy: IsFloat64ConstantMatcher::destroy,
            delete: |p0| unsafe {
                IsFloat64ConstantMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsFloat64ConstantMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsFloat64ConstantMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSelectMatcher {
    pub base: TestNodeMatcher,
    pub type_matcher: Matcher<MachineRepresentation>,
    pub value0_matcher: Matcher<*mut Node>,
    pub value1_matcher: Matcher<*mut Node>,
    pub value2_matcher: Matcher<*mut Node>,
}

impl IsSelectMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value2_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value1_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value0_matcher);
        <Matcher<MachineRepresentation>>::destroy_machine_representation(&raw mut (*this).type_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        type_matcher: *const Matcher<MachineRepresentation>,
        value0_matcher: *const Matcher<*mut Node>,
        value1_matcher: *const Matcher<*mut Node>,
        value2_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Select),
            type_matcher: <Matcher<MachineRepresentation>>::new_copy(type_matcher),
            value0_matcher: <Matcher<*mut Node>>::new_copy(value0_matcher),
            value1_matcher: <Matcher<*mut Node>>::new_copy(value1_matcher),
            value2_matcher: <Matcher<*mut Node>>::new_copy(value2_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_SELECT_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose representation (".as_ptr());
        <MatcherBase<MachineRepresentation>>::describe_to(&raw const (*this).type_matcher.base, os);
        print_str(os, c"), value0 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value0_matcher.base, os);
        print_str(os, c"), value1 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value1_matcher.base, os);
        print_str(os, c") and value2 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value2_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<MachineRepresentation>(
                &(*select_parameters_of(Node::op(node))).representation(),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"representation".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).type_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"value0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).value0_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"value1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).value1_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 2),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"value2".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).value2_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSelectMatcherVtable {
    pub destroy: unsafe fn(*mut IsSelectMatcher),
    pub delete: unsafe fn(*mut IsSelectMatcher),
    pub describe_to: unsafe fn(*const IsSelectMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsSelectMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsSelectMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_SELECT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsSelectMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsSelectMatcherVtable {
        destroy: IsSelectMatcher::destroy,
        delete: |p0| unsafe {
            IsSelectMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsSelectMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsSelectMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhiMatcher {
    pub base: TestNodeMatcher,
    pub type_matcher: Matcher<MachineRepresentation>,
    pub value0_matcher: Matcher<*mut Node>,
    pub value1_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsPhiMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value1_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value0_matcher);
        <Matcher<MachineRepresentation>>::destroy_machine_representation(&raw mut (*this).type_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        type_matcher: *const Matcher<MachineRepresentation>,
        value0_matcher: *const Matcher<*mut Node>,
        value1_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Phi),
            type_matcher: <Matcher<MachineRepresentation>>::new_copy(type_matcher),
            value0_matcher: <Matcher<*mut Node>>::new_copy(value0_matcher),
            value1_matcher: <Matcher<*mut Node>>::new_copy(value1_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_PHI_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose representation (".as_ptr());
        <MatcherBase<MachineRepresentation>>::describe_to(&raw const (*this).type_matcher.base, os);
        print_str(os, c"), value0 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value0_matcher.base, os);
        print_str(os, c"), value1 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value1_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<MachineRepresentation>(
                &phi_representation_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"representation".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).type_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"value0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).value0_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"value1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).value1_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhiMatcherVtable {
    pub destroy: unsafe fn(*mut IsPhiMatcher),
    pub delete: unsafe fn(*mut IsPhiMatcher),
    pub describe_to: unsafe fn(*const IsPhiMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsPhiMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsPhiMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_PHI_MATCHER_VTABLE: rt::Const<(rt::VTable<IsPhiMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsPhiMatcherVtable {
        destroy: IsPhiMatcher::destroy,
        delete: |p0| unsafe {
            IsPhiMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsPhiMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsPhiMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhi2Matcher {
    pub base: TestNodeMatcher,
    pub type_matcher: Matcher<MachineRepresentation>,
    pub value0_matcher: Matcher<*mut Node>,
    pub value1_matcher: Matcher<*mut Node>,
    pub value2_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsPhi2Matcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value2_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value1_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value0_matcher);
        <Matcher<MachineRepresentation>>::destroy_machine_representation(&raw mut (*this).type_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        type_matcher: *const Matcher<MachineRepresentation>,
        value0_matcher: *const Matcher<*mut Node>,
        value1_matcher: *const Matcher<*mut Node>,
        value2_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::Phi);
        *(this as *mut *const rt::Table) = &raw const IS_PHI2_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).type_matcher = <Matcher<MachineRepresentation>>::new_copy(type_matcher);
        (*this).value0_matcher = <Matcher<*mut Node>>::new_copy(value0_matcher);
        (*this).value1_matcher = <Matcher<*mut Node>>::new_copy(value1_matcher);
        (*this).value2_matcher = <Matcher<*mut Node>>::new_copy(value2_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose representation (".as_ptr());
        <MatcherBase<MachineRepresentation>>::describe_to(&raw const (*this).type_matcher.base, os);
        print_str(os, c"), value0 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value0_matcher.base, os);
        print_str(os, c"), value1 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value1_matcher.base, os);
        print_str(os, c"), value2 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value2_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<MachineRepresentation>(
                &phi_representation_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"representation".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).type_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"value0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).value0_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"value1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).value1_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 2),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"value2".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).value2_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhi2MatcherVtable {
    pub destroy: unsafe fn(*mut IsPhi2Matcher),
    pub delete: unsafe fn(*mut IsPhi2Matcher),
    pub describe_to: unsafe fn(*const IsPhi2Matcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsPhi2Matcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsPhi2Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_PHI2_MATCHER_VTABLE: rt::Const<(rt::VTable<IsPhi2MatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsPhi2MatcherVtable {
        destroy: IsPhi2Matcher::destroy,
        delete: |p0| unsafe {
            IsPhi2Matcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsPhi2Matcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsPhi2Matcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsEffectPhiMatcher {
    pub base: TestNodeMatcher,
    pub effect0_matcher: Matcher<*mut Node>,
    pub effect1_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsEffectPhiMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect1_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect0_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        effect0_matcher: *const Matcher<*mut Node>,
        effect1_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::EffectPhi),
            effect0_matcher: <Matcher<*mut Node>>::new_copy(effect0_matcher),
            effect1_matcher: <Matcher<*mut Node>>::new_copy(effect1_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_EFFECT_PHI_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c"), effect0 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect0_matcher.base, os);
        print_str(os, c"), effect1 (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect1_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"effect0".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).effect0_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"effect1".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).effect1_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsEffectPhiMatcherVtable {
    pub destroy: unsafe fn(*mut IsEffectPhiMatcher),
    pub delete: unsafe fn(*mut IsEffectPhiMatcher),
    pub describe_to: unsafe fn(*const IsEffectPhiMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsEffectPhiMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsEffectPhiMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_EFFECT_PHI_MATCHER_VTABLE: rt::Const<(rt::VTable<IsEffectPhiMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsEffectPhiMatcherVtable {
            destroy: IsEffectPhiMatcher::destroy,
            delete: |p0| unsafe {
                IsEffectPhiMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsEffectPhiMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsEffectPhiMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsProjectionMatcher {
    pub base: TestNodeMatcher,
    pub index_matcher: Matcher<usize>,
    pub base_matcher: Matcher<*mut Node>,
}

impl IsProjectionMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<usize>>::destroy_usize(&raw mut (*this).index_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(index_matcher: *const Matcher<usize>, base_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Projection),
            index_matcher: <Matcher<usize>>::new_copy(index_matcher),
            base_matcher: <Matcher<*mut Node>>::new_copy(base_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_PROJECTION_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose index (".as_ptr());
        <MatcherBase<usize>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c") and base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<usize>(
                op_parameter::<usize, OpEqualTo<usize>, OpHash<usize>>(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).index_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsProjectionMatcherVtable {
    pub destroy: unsafe fn(*mut IsProjectionMatcher),
    pub delete: unsafe fn(*mut IsProjectionMatcher),
    pub describe_to: unsafe fn(*const IsProjectionMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsProjectionMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsProjectionMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_PROJECTION_MATCHER_VTABLE: rt::Const<(rt::VTable<IsProjectionMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsProjectionMatcherVtable {
            destroy: IsProjectionMatcher::destroy,
            delete: |p0| unsafe {
                IsProjectionMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsProjectionMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsProjectionMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCallMatcher {
    pub base: TestNodeMatcher,
    pub descriptor_matcher: Matcher<*const CallDescriptor>,
    pub value_matchers: VectorNodePtrMatcherAllocator,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsCallMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        VectorNodePtrMatcherAllocator::destroy_17(&raw mut (*this).value_matchers);
        <Matcher<*const CallDescriptor>>::destroy_call_descriptor(&raw mut (*this).descriptor_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        descriptor_matcher: *const Matcher<*const CallDescriptor>,
        value_matchers: *const VectorNodePtrMatcherAllocator,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::Call);
        *(this as *mut *const rt::Table) = &raw const IS_CALL_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).descriptor_matcher = <Matcher<*const CallDescriptor>>::new_copy(descriptor_matcher);
        VectorNodePtrMatcherAllocator::construct_copy_vector_2(&raw mut (*this).value_matchers, value_matchers);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        for i in 0..VectorNodePtrMatcherAllocator::size(&raw const (*this).value_matchers) {
            if i == 0 {
                print_str(os, c" whose value0 (".as_ptr());
            } else {
                print_str(basic_ostream::shl_usize(print_str(os, c"), value".as_ptr()), i), c" (".as_ptr());
            }
            <MatcherBase<*mut Node>>::describe_to(
                VectorNodePtrMatcherAllocator::index_const(&raw const (*this).value_matchers, i)
                    as *const MatcherBase<*mut Node>,
                os,
            );
        }
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        if {
            rt::temp!(t, basic_string<i8>);
            !TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
                || !print_match_and_explain::<*const CallDescriptor>(
                    &call_descriptor_of(Node::op(node)),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"descriptor".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const (*this).descriptor_matcher,
                    listener,
                )
        } {
            return false;
        }
        for i in 0..VectorNodePtrMatcherAllocator::size(&raw const (*this).value_matchers) {
            rt::object!(ost = basic_ostringstream::construct());
            basic_ostream::shl_usize(print_str(ost as *mut basic_ostream, c"value".as_ptr()), i);
            if {
                rt::temp!(t, basic_string<i8>);
                !print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, i as i32),
                    {
                        basic_ostringstream::str(t.p(), ost);
                        t.live()
                    },
                    VectorNodePtrMatcherAllocator::index_const(&raw const (*this).value_matchers, i),
                    listener,
                )
            } {
                return false;
            }
        }
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::first_effect_index(node) < Node::input_count(node) {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < Node::input_count(node) {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
            print_match_and_explain::<*mut Node>(
                &raw const effect_node,
                t.live(),
                &raw const (*this).effect_matcher,
                listener,
            ) && print_match_and_explain::<*mut Node>(
                &raw const control_node,
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCallMatcherVtable {
    pub destroy: unsafe fn(*mut IsCallMatcher),
    pub delete: unsafe fn(*mut IsCallMatcher),
    pub describe_to: unsafe fn(*const IsCallMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsCallMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsCallMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_CALL_MATCHER_VTABLE: rt::Const<(rt::VTable<IsCallMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsCallMatcherVtable {
        destroy: IsCallMatcher::destroy,
        delete: |p0| unsafe {
            IsCallMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsCallMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsCallMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTailCallMatcher {
    pub base: TestNodeMatcher,
    pub descriptor_matcher: Matcher<*const CallDescriptor>,
    pub value_matchers: VectorNodePtrMatcherAllocator,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsTailCallMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        VectorNodePtrMatcherAllocator::destroy_17(&raw mut (*this).value_matchers);
        <Matcher<*const CallDescriptor>>::destroy_call_descriptor(&raw mut (*this).descriptor_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        descriptor_matcher: *const Matcher<*const CallDescriptor>,
        value_matchers: *const VectorNodePtrMatcherAllocator,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::TailCall);
        *(this as *mut *const rt::Table) = &raw const IS_TAIL_CALL_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).descriptor_matcher = <Matcher<*const CallDescriptor>>::new_copy(descriptor_matcher);
        VectorNodePtrMatcherAllocator::construct_copy_vector_2(&raw mut (*this).value_matchers, value_matchers);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        for i in 0..VectorNodePtrMatcherAllocator::size(&raw const (*this).value_matchers) {
            if i == 0 {
                print_str(os, c" whose value0 (".as_ptr());
            } else {
                print_str(basic_ostream::shl_usize(print_str(os, c"), value".as_ptr()), i), c" (".as_ptr());
            }
            <MatcherBase<*mut Node>>::describe_to(
                VectorNodePtrMatcherAllocator::index_const(&raw const (*this).value_matchers, i)
                    as *const MatcherBase<*mut Node>,
                os,
            );
        }
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        if {
            rt::temp!(t, basic_string<i8>);
            !TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
                || !print_match_and_explain::<*const CallDescriptor>(
                    &call_descriptor_of(Node::op(node)),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"descriptor".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const (*this).descriptor_matcher,
                    listener,
                )
        } {
            return false;
        }
        for i in 0..VectorNodePtrMatcherAllocator::size(&raw const (*this).value_matchers) {
            rt::object!(ost = basic_ostringstream::construct());
            basic_ostream::shl_usize(print_str(ost as *mut basic_ostream, c"value".as_ptr()), i);
            if {
                rt::temp!(t, basic_string<i8>);
                !print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, i as i32),
                    {
                        basic_ostringstream::str(t.p(), ost);
                        t.live()
                    },
                    VectorNodePtrMatcherAllocator::index_const(&raw const (*this).value_matchers, i),
                    listener,
                )
            } {
                return false;
            }
        }
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::first_effect_index(node) < Node::input_count(node) {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < Node::input_count(node) {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
            print_match_and_explain::<*mut Node>(
                &raw const effect_node,
                t.live(),
                &raw const (*this).effect_matcher,
                listener,
            ) && print_match_and_explain::<*mut Node>(
                &raw const control_node,
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTailCallMatcherVtable {
    pub destroy: unsafe fn(*mut IsTailCallMatcher),
    pub delete: unsafe fn(*mut IsTailCallMatcher),
    pub describe_to: unsafe fn(*const IsTailCallMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsTailCallMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsTailCallMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_TAIL_CALL_MATCHER_VTABLE: rt::Const<(rt::VTable<IsTailCallMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsTailCallMatcherVtable {
            destroy: IsTailCallMatcher::destroy,
            delete: |p0| unsafe {
                IsTailCallMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsTailCallMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsTailCallMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSpeculativeBinopMatcher {
    pub base: TestNodeMatcher,
    pub hint_matcher: Matcher<NumberOperationHint>,
    pub lhs_matcher: Matcher<*mut Node>,
    pub rhs_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsSpeculativeBinopMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).rhs_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).lhs_matcher);
        <Matcher<NumberOperationHint>>::destroy_number_operation_hint(&raw mut (*this).hint_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        opcode: IrOpcodeValue,
        hint_matcher: *const Matcher<NumberOperationHint>,
        lhs_matcher: *const Matcher<*mut Node>,
        rhs_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(opcode);
        *(this as *mut *const rt::Table) = &raw const IS_SPECULATIVE_BINOP_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).hint_matcher = <Matcher<NumberOperationHint>>::new_copy(hint_matcher);
        (*this).lhs_matcher = <Matcher<*mut Node>>::new_copy(lhs_matcher);
        (*this).rhs_matcher = <Matcher<*mut Node>>::new_copy(rhs_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<NumberOperationHint>(
                &number_operation_hint_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"hints".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).hint_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"lhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).lhs_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"rhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).rhs_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSpeculativeBinopMatcherVtable {
    pub destroy: unsafe fn(*mut IsSpeculativeBinopMatcher),
    pub delete: unsafe fn(*mut IsSpeculativeBinopMatcher),
    pub describe_to: unsafe fn(*const IsSpeculativeBinopMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsSpeculativeBinopMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsSpeculativeBinopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_SPECULATIVE_BINOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsSpeculativeBinopMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsSpeculativeBinopMatcherVtable {
            destroy: IsSpeculativeBinopMatcher::destroy,
            delete: |p0| unsafe {
                IsSpeculativeBinopMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe { TestNodeMatcher::describe_to(p0 as *const TestNodeMatcher, p1) },
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsSpeculativeBinopMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAllocateMatcher {
    pub base: TestNodeMatcher,
    pub size_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsAllocateMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).size_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        size_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Allocate),
            size_matcher: <Matcher<*mut Node>>::new_copy(size_matcher),
            effect_matcher: <Matcher<*mut Node>>::new_copy(effect_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_ALLOCATE_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"size".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).size_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAllocateMatcherVtable {
    pub destroy: unsafe fn(*mut IsAllocateMatcher),
    pub delete: unsafe fn(*mut IsAllocateMatcher),
    pub describe_to: unsafe fn(*const IsAllocateMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsAllocateMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsAllocateMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_ALLOCATE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsAllocateMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsAllocateMatcherVtable {
            destroy: IsAllocateMatcher::destroy,
            delete: |p0| unsafe {
                IsAllocateMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: |p0, p1| unsafe { TestNodeMatcher::describe_to(p0 as *const TestNodeMatcher, p1) },
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsAllocateMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFieldMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<FieldAccess>,
    pub base_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsLoadFieldMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<FieldAccess>>::destroy_field_access(&raw mut (*this).access_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        access_matcher: *const Matcher<FieldAccess>,
        base_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::LoadField),
            access_matcher: <Matcher<FieldAccess>>::new_copy(access_matcher),
            base_matcher: <Matcher<*mut Node>>::new_copy(base_matcher),
            effect_matcher: <Matcher<*mut Node>>::new_copy(effect_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_LOAD_FIELD_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose access (".as_ptr());
        <MatcherBase<FieldAccess>>::describe_to(&raw const (*this).access_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<FieldAccess>(
                field_access_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).access_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFieldMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadFieldMatcher),
    pub delete: unsafe fn(*mut IsLoadFieldMatcher),
    pub describe_to: unsafe fn(*const IsLoadFieldMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadFieldMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsLoadFieldMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_LOAD_FIELD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadFieldMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadFieldMatcherVtable {
            destroy: IsLoadFieldMatcher::destroy,
            delete: |p0| unsafe {
                IsLoadFieldMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsLoadFieldMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsLoadFieldMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreFieldMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<FieldAccess>,
    pub base_matcher: Matcher<*mut Node>,
    pub value_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsStoreFieldMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<FieldAccess>>::destroy_field_access(&raw mut (*this).access_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        access_matcher: *const Matcher<FieldAccess>,
        base_matcher: *const Matcher<*mut Node>,
        value_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::StoreField);
        *(this as *mut *const rt::Table) = &raw const IS_STORE_FIELD_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).access_matcher = <Matcher<FieldAccess>>::new_copy(access_matcher);
        (*this).base_matcher = <Matcher<*mut Node>>::new_copy(base_matcher);
        (*this).value_matcher = <Matcher<*mut Node>>::new_copy(value_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose access (".as_ptr());
        <MatcherBase<FieldAccess>>::describe_to(&raw const (*this).access_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<FieldAccess>(
                field_access_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).access_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreFieldMatcherVtable {
    pub destroy: unsafe fn(*mut IsStoreFieldMatcher),
    pub delete: unsafe fn(*mut IsStoreFieldMatcher),
    pub describe_to: unsafe fn(*const IsStoreFieldMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsStoreFieldMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsStoreFieldMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_STORE_FIELD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStoreFieldMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStoreFieldMatcherVtable {
            destroy: IsStoreFieldMatcher::destroy,
            delete: |p0| unsafe {
                IsStoreFieldMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsStoreFieldMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsStoreFieldMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadElementMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<ElementAccess>,
    pub base_matcher: Matcher<*mut Node>,
    pub index_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsLoadElementMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).index_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<ElementAccess>>::destroy_element_access(&raw mut (*this).access_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        access_matcher: *const Matcher<ElementAccess>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::LoadElement);
        *(this as *mut *const rt::Table) = &raw const IS_LOAD_ELEMENT_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).access_matcher = <Matcher<ElementAccess>>::new_copy(access_matcher);
        (*this).base_matcher = <Matcher<*mut Node>>::new_copy(base_matcher);
        (*this).index_matcher = <Matcher<*mut Node>>::new_copy(index_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose access (".as_ptr());
        <MatcherBase<ElementAccess>>::describe_to(&raw const (*this).access_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), index (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<ElementAccess>(
                element_access_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).access_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).index_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadElementMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadElementMatcher),
    pub delete: unsafe fn(*mut IsLoadElementMatcher),
    pub describe_to: unsafe fn(*const IsLoadElementMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadElementMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsLoadElementMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_LOAD_ELEMENT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadElementMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadElementMatcherVtable {
            destroy: IsLoadElementMatcher::destroy,
            delete: |p0| unsafe {
                IsLoadElementMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsLoadElementMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsLoadElementMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreElementMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<ElementAccess>,
    pub base_matcher: Matcher<*mut Node>,
    pub index_matcher: Matcher<*mut Node>,
    pub value_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsStoreElementMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).index_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<ElementAccess>>::destroy_element_access(&raw mut (*this).access_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        access_matcher: *const Matcher<ElementAccess>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
        value_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::StoreElement);
        *(this as *mut *const rt::Table) = &raw const IS_STORE_ELEMENT_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).access_matcher = <Matcher<ElementAccess>>::new_copy(access_matcher);
        (*this).base_matcher = <Matcher<*mut Node>>::new_copy(base_matcher);
        (*this).index_matcher = <Matcher<*mut Node>>::new_copy(index_matcher);
        (*this).value_matcher = <Matcher<*mut Node>>::new_copy(value_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose access (".as_ptr());
        <MatcherBase<ElementAccess>>::describe_to(&raw const (*this).access_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), index (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c"), value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        rt::temp!(t_5, basic_string<i8>);
        rt::temp!(t_6, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<ElementAccess>(
                element_access_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).access_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).base_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).index_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 2),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).value_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_5.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_6.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreElementMatcherVtable {
    pub destroy: unsafe fn(*mut IsStoreElementMatcher),
    pub delete: unsafe fn(*mut IsStoreElementMatcher),
    pub describe_to: unsafe fn(*const IsStoreElementMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsStoreElementMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsStoreElementMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_STORE_ELEMENT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStoreElementMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStoreElementMatcherVtable {
            destroy: IsStoreElementMatcher::destroy,
            delete: |p0| unsafe {
                IsStoreElementMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsStoreElementMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsStoreElementMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineType>,
    pub base_matcher: Matcher<*mut Node>,
    pub index_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsLoadMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).index_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<MachineType>>::destroy_machine_type(&raw mut (*this).rep_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose rep (".as_ptr());
        <MatcherBase<MachineType>>::describe_to(&raw const (*this).rep_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), index (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::Load);
        *(this as *mut *const rt::Table) = &raw const IS_LOAD_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher = <Matcher<MachineType>>::new_copy(rep_matcher);
        (*this).base_matcher = <Matcher<*mut Node>>::new_copy(base_matcher);
        (*this).index_matcher = <Matcher<*mut Node>>::new_copy(index_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::first_effect_index(node) < Node::input_count(node) {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < Node::input_count(node) {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        let rep: MachineType = if matches!(Node::opcode(node), IrOpcodeValue::LoadFromObject) {
            (*object_access_of(Node::op(node))).machine_type
        } else {
            load_representation_of(Node::op(node))
        };
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
                && print_match_and_explain::<MachineType>(
                    &raw const rep,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const (*this).rep_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 0),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 1),
                    {
                        <basic_string<i8>>::construct_with_s(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const effect_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).effect_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const control_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).control_matcher,
                    listener,
                )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadMatcher),
    pub delete: unsafe fn(*mut IsLoadMatcher),
    pub describe_to: unsafe fn(*const IsLoadMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsLoadMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_LOAD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsLoadMatcherVtable {
        destroy: IsLoadMatcher::destroy,
        delete: |p0| unsafe {
            IsLoadMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsLoadMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsLoadMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedLoadMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineType>,
    pub base_matcher: Matcher<*mut Node>,
    pub index_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsUnalignedLoadMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).index_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<MachineType>>::destroy_machine_type(&raw mut (*this).rep_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose rep (".as_ptr());
        <MatcherBase<MachineType>>::describe_to(&raw const (*this).rep_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), index (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::UnalignedLoad);
        *(this as *mut *const rt::Table) = &raw const IS_UNALIGNED_LOAD_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher = <Matcher<MachineType>>::new_copy(rep_matcher);
        (*this).base_matcher = <Matcher<*mut Node>>::new_copy(base_matcher);
        (*this).index_matcher = <Matcher<*mut Node>>::new_copy(index_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::first_effect_index(node) < Node::input_count(node) {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < Node::input_count(node) {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        let rep: MachineType = if matches!(Node::opcode(node), IrOpcodeValue::LoadFromObject) {
            (*object_access_of(Node::op(node))).machine_type
        } else {
            load_representation_of(Node::op(node))
        };
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
                && print_match_and_explain::<MachineType>(
                    &raw const rep,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const (*this).rep_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 0),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 1),
                    {
                        <basic_string<i8>>::construct_with_s(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const effect_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).effect_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const control_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).control_matcher,
                    listener,
                )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedLoadMatcherVtable {
    pub destroy: unsafe fn(*mut IsUnalignedLoadMatcher),
    pub delete: unsafe fn(*mut IsUnalignedLoadMatcher),
    pub describe_to: unsafe fn(*const IsUnalignedLoadMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsUnalignedLoadMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsUnalignedLoadMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_UNALIGNED_LOAD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsUnalignedLoadMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsUnalignedLoadMatcherVtable {
            destroy: IsUnalignedLoadMatcher::destroy,
            delete: |p0| unsafe {
                IsUnalignedLoadMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsUnalignedLoadMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsUnalignedLoadMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFromObjectMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineType>,
    pub base_matcher: Matcher<*mut Node>,
    pub index_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsLoadFromObjectMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).index_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<MachineType>>::destroy_machine_type(&raw mut (*this).rep_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose rep (".as_ptr());
        <MatcherBase<MachineType>>::describe_to(&raw const (*this).rep_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), index (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::LoadFromObject);
        *(this as *mut *const rt::Table) = &raw const IS_LOAD_FROM_OBJECT_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher = <Matcher<MachineType>>::new_copy(rep_matcher);
        (*this).base_matcher = <Matcher<*mut Node>>::new_copy(base_matcher);
        (*this).index_matcher = <Matcher<*mut Node>>::new_copy(index_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::first_effect_index(node) < Node::input_count(node) {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < Node::input_count(node) {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        let rep: MachineType = if matches!(Node::opcode(node), IrOpcodeValue::LoadFromObject) {
            (*object_access_of(Node::op(node))).machine_type
        } else {
            load_representation_of(Node::op(node))
        };
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
                && print_match_and_explain::<MachineType>(
                    &raw const rep,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const (*this).rep_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 0),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 1),
                    {
                        <basic_string<i8>>::construct_with_s(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const effect_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_4.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).effect_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const control_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_5.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).control_matcher,
                    listener,
                )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFromObjectMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadFromObjectMatcher),
    pub delete: unsafe fn(*mut IsLoadFromObjectMatcher),
    pub describe_to: unsafe fn(*const IsLoadFromObjectMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadFromObjectMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsLoadFromObjectMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_LOAD_FROM_OBJECT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadFromObjectMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadFromObjectMatcherVtable {
            destroy: IsLoadFromObjectMatcher::destroy,
            delete: |p0| unsafe {
                IsLoadFromObjectMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsLoadFromObjectMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsLoadFromObjectMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadImmutableMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineType>,
    pub base_matcher: Matcher<*mut Node>,
    pub index_matcher: Matcher<*mut Node>,
}

impl IsLoadImmutableMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).index_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<MachineType>>::destroy_machine_type(&raw mut (*this).rep_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        rep_matcher: *const Matcher<MachineType>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::LoadImmutable),
            rep_matcher: <Matcher<MachineType>>::new_copy(rep_matcher),
            base_matcher: <Matcher<*mut Node>>::new_copy(base_matcher),
            index_matcher: <Matcher<*mut Node>>::new_copy(index_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_LOAD_IMMUTABLE_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose rep (".as_ptr());
        <MatcherBase<MachineType>>::describe_to(&raw const (*this).rep_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c") and index (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let rep = load_representation_of(Node::op(node));
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
                && print_match_and_explain::<MachineType>(
                    &raw const rep,
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const (*this).rep_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 0),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 1),
                    {
                        <basic_string<i8>>::construct_with_s(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher,
                    listener,
                )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadImmutableMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadImmutableMatcher),
    pub delete: unsafe fn(*mut IsLoadImmutableMatcher),
    pub describe_to: unsafe fn(*const IsLoadImmutableMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadImmutableMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsLoadImmutableMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_LOAD_IMMUTABLE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadImmutableMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadImmutableMatcherVtable {
            destroy: IsLoadImmutableMatcher::destroy,
            delete: |p0| unsafe {
                IsLoadImmutableMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsLoadImmutableMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsLoadImmutableMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<StoreRepresentation>,
    pub base_matcher: Matcher<*mut Node>,
    pub index_matcher: Matcher<*mut Node>,
    pub value_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsStoreMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).index_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<StoreRepresentation>>::destroy_store_representation(&raw mut (*this).rep_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose rep (".as_ptr());
        <MatcherBase<StoreRepresentation>>::describe_to(&raw const (*this).rep_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), index (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c"), value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        rep_matcher: *const Matcher<StoreRepresentation>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
        value_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::Store);
        *(this as *mut *const rt::Table) = &raw const IS_STORE_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher = <Matcher<StoreRepresentation>>::new_copy(rep_matcher);
        (*this).base_matcher = <Matcher<*mut Node>>::new_copy(base_matcher);
        (*this).index_matcher = <Matcher<*mut Node>>::new_copy(index_matcher);
        (*this).value_matcher = <Matcher<*mut Node>>::new_copy(value_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::first_effect_index(node) < Node::input_count(node) {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < Node::input_count(node) {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
                && print_match_and_explain::<StoreRepresentation>(
                    op_parameter::<StoreRepresentation, OpEqualTo<StoreRepresentation>, OpHash<StoreRepresentation>>(
                        Node::op(node),
                    ),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const (*this).rep_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 0),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 1),
                    {
                        <basic_string<i8>>::construct_with_s(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 2),
                    {
                        <basic_string<i8>>::construct_with_s(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).value_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const effect_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_5.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).effect_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const control_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_6.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    &raw const (*this).control_matcher,
                    listener,
                )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreMatcherVtable {
    pub destroy: unsafe fn(*mut IsStoreMatcher),
    pub delete: unsafe fn(*mut IsStoreMatcher),
    pub describe_to: unsafe fn(*const IsStoreMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsStoreMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsStoreMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_STORE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStoreMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsStoreMatcherVtable {
        destroy: IsStoreMatcher::destroy,
        delete: |p0| unsafe {
            IsStoreMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsStoreMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsStoreMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedStoreMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineRepresentation>,
    pub base_matcher: Matcher<*mut Node>,
    pub index_matcher: Matcher<*mut Node>,
    pub value_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsUnalignedStoreMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).index_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<MachineRepresentation>>::destroy_machine_representation(&raw mut (*this).rep_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose rep (".as_ptr());
        <MatcherBase<MachineRepresentation>>::describe_to(&raw const (*this).rep_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), index (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c"), value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        rep_matcher: *const Matcher<MachineRepresentation>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
        value_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::UnalignedStore);
        *(this as *mut *const rt::Table) = &raw const IS_UNALIGNED_STORE_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher = <Matcher<MachineRepresentation>>::new_copy(rep_matcher);
        (*this).base_matcher = <Matcher<*mut Node>>::new_copy(base_matcher);
        (*this).index_matcher = <Matcher<*mut Node>>::new_copy(index_matcher);
        (*this).value_matcher = <Matcher<*mut Node>>::new_copy(value_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::first_effect_index(node) < Node::input_count(node) {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < Node::input_count(node) {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
                && print_match_and_explain::<MachineRepresentation>(
                    op_parameter::<
                        MachineRepresentation,
                        OpEqualTo<MachineRepresentation>,
                        OpHash<MachineRepresentation>,
                    >(Node::op(node)),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const (*this).rep_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 0),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 1),
                    {
                        <basic_string<i8>>::construct_with_s(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 2),
                    {
                        <basic_string<i8>>::construct_with_s(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).value_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const effect_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_5.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).effect_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const control_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_6.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    &raw const (*this).control_matcher,
                    listener,
                )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedStoreMatcherVtable {
    pub destroy: unsafe fn(*mut IsUnalignedStoreMatcher),
    pub delete: unsafe fn(*mut IsUnalignedStoreMatcher),
    pub describe_to: unsafe fn(*const IsUnalignedStoreMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsUnalignedStoreMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsUnalignedStoreMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_UNALIGNED_STORE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsUnalignedStoreMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsUnalignedStoreMatcherVtable {
            destroy: IsUnalignedStoreMatcher::destroy,
            delete: |p0| unsafe {
                IsUnalignedStoreMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsUnalignedStoreMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsUnalignedStoreMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreToObjectMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<ObjectAccess>,
    pub base_matcher: Matcher<*mut Node>,
    pub index_matcher: Matcher<*mut Node>,
    pub value_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsStoreToObjectMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).value_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).index_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        <Matcher<ObjectAccess>>::destroy_object_access(&raw mut (*this).rep_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose rep (".as_ptr());
        <MatcherBase<ObjectAccess>>::describe_to(&raw const (*this).rep_matcher.base, os);
        print_str(os, c"), base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), index (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c"), value (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).value_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        rep_matcher: *const Matcher<ObjectAccess>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
        value_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) {
        *(this as *mut TestNodeMatcher) = TestNodeMatcher::new(IrOpcodeValue::StoreToObject);
        *(this as *mut *const rt::Table) = &raw const IS_STORE_TO_OBJECT_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        (*this).rep_matcher = <Matcher<ObjectAccess>>::new_copy(rep_matcher);
        (*this).base_matcher = <Matcher<*mut Node>>::new_copy(base_matcher);
        (*this).index_matcher = <Matcher<*mut Node>>::new_copy(index_matcher);
        (*this).value_matcher = <Matcher<*mut Node>>::new_copy(value_matcher);
        (*this).effect_matcher = <Matcher<*mut Node>>::new_copy(effect_matcher);
        (*this).control_matcher = <Matcher<*mut Node>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        let mut effect_node: *mut Node = std::ptr::null_mut::<Node>();
        let mut control_node: *mut Node = std::ptr::null_mut::<Node>();
        if NodeProperties::first_effect_index(node) < Node::input_count(node) {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < Node::input_count(node) {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
                && print_match_and_explain::<ObjectAccess>(
                    op_parameter::<ObjectAccess, OpEqualTo<ObjectAccess>, OpHash<ObjectAccess>>(Node::op(node)),
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const (*this).rep_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 0),
                    {
                        <basic_string<i8>>::construct_with_s(t_2.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    &raw const (*this).base_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 1),
                    {
                        <basic_string<i8>>::construct_with_s(t_3.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    &raw const (*this).index_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &NodeProperties::get_value_input(node, 2),
                    {
                        <basic_string<i8>>::construct_with_s(t_4.p(), c"value".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    &raw const (*this).value_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const effect_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_5.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    &raw const (*this).effect_matcher,
                    listener,
                )
                && print_match_and_explain::<*mut Node>(
                    &raw const control_node,
                    {
                        <basic_string<i8>>::construct_with_s(t_6.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    &raw const (*this).control_matcher,
                    listener,
                )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreToObjectMatcherVtable {
    pub destroy: unsafe fn(*mut IsStoreToObjectMatcher),
    pub delete: unsafe fn(*mut IsStoreToObjectMatcher),
    pub describe_to: unsafe fn(*const IsStoreToObjectMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsStoreToObjectMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsStoreToObjectMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_STORE_TO_OBJECT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStoreToObjectMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStoreToObjectMatcherVtable {
            destroy: IsStoreToObjectMatcher::destroy,
            delete: |p0| unsafe {
                IsStoreToObjectMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsStoreToObjectMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsStoreToObjectMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStackSlotMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<StackSlotRepresentation>,
}

impl IsStackSlotMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<StackSlotRepresentation>>::destroy_stack_slot_representation(&raw mut (*this).rep_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(rep_matcher: *const Matcher<StackSlotRepresentation>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::StackSlot),
            rep_matcher: <Matcher<StackSlotRepresentation>>::new_copy(rep_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_STACK_SLOT_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose rep (".as_ptr());
        <MatcherBase<StackSlotRepresentation>>::describe_to(&raw const (*this).rep_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<StackSlotRepresentation>(
                stack_slot_representation_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"rep".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).rep_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStackSlotMatcherVtable {
    pub destroy: unsafe fn(*mut IsStackSlotMatcher),
    pub delete: unsafe fn(*mut IsStackSlotMatcher),
    pub describe_to: unsafe fn(*const IsStackSlotMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsStackSlotMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsStackSlotMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_STACK_SLOT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStackSlotMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStackSlotMatcherVtable {
            destroy: IsStackSlotMatcher::destroy,
            delete: |p0| unsafe {
                IsStackSlotMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsStackSlotMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsStackSlotMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsToNumberMatcher {
    pub base: TestNodeMatcher,
    pub base_matcher: Matcher<*mut Node>,
    pub context_matcher: Matcher<*mut Node>,
    pub effect_matcher: Matcher<*mut Node>,
    pub control_matcher: Matcher<*mut Node>,
}

impl IsToNumberMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).control_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).effect_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).context_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).base_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        base_matcher: *const Matcher<*mut Node>,
        context_matcher: *const Matcher<*mut Node>,
        effect_matcher: *const Matcher<*mut Node>,
        control_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::JSToNumber),
            base_matcher: <Matcher<*mut Node>>::new_copy(base_matcher),
            context_matcher: <Matcher<*mut Node>>::new_copy(context_matcher),
            effect_matcher: <Matcher<*mut Node>>::new_copy(effect_matcher),
            control_matcher: <Matcher<*mut Node>>::new_copy(control_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_TO_NUMBER_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose base (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).base_matcher.base, os);
        print_str(os, c"), context (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).context_matcher.base, os);
        print_str(os, c"), effect (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).effect_matcher.base, os);
        print_str(os, c") and control (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).control_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"base".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).base_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_context_input(node),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"context".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).context_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_effect_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"effect".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).effect_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_control_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"control".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).control_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsToNumberMatcherVtable {
    pub destroy: unsafe fn(*mut IsToNumberMatcher),
    pub delete: unsafe fn(*mut IsToNumberMatcher),
    pub describe_to: unsafe fn(*const IsToNumberMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsToNumberMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsToNumberMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_TO_NUMBER_MATCHER_VTABLE: rt::Const<(rt::VTable<IsToNumberMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsToNumberMatcherVtable {
            destroy: IsToNumberMatcher::destroy,
            delete: |p0| unsafe {
                IsToNumberMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsToNumberMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsToNumberMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadContextNoCellMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<ContextAccess>,
    pub context_matcher: Matcher<*mut Node>,
}

impl IsLoadContextNoCellMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).context_matcher);
        <Matcher<ContextAccess>>::destroy_context_access(&raw mut (*this).access_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        access_matcher: *const Matcher<ContextAccess>,
        context_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::JSLoadContextNoCell),
            access_matcher: <Matcher<ContextAccess>>::new_copy(access_matcher),
            context_matcher: <Matcher<*mut Node>>::new_copy(context_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_LOAD_CONTEXT_NO_CELL_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose access (".as_ptr());
        <MatcherBase<ContextAccess>>::describe_to(&raw const (*this).access_matcher.base, os);
        print_str(os, c") and context (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).context_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<ContextAccess>(
                context_access_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"access".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).access_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_context_input(node),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"context".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).context_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadContextNoCellMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadContextNoCellMatcher),
    pub delete: unsafe fn(*mut IsLoadContextNoCellMatcher),
    pub describe_to: unsafe fn(*const IsLoadContextNoCellMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadContextNoCellMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsLoadContextNoCellMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_LOAD_CONTEXT_NO_CELL_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadContextNoCellMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsLoadContextNoCellMatcherVtable {
            destroy: IsLoadContextNoCellMatcher::destroy,
            delete: |p0| unsafe {
                IsLoadContextNoCellMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsLoadContextNoCellMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsLoadContextNoCellMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsQuadopMatcher {
    pub base: TestNodeMatcher,
    pub a_matcher: Matcher<*mut Node>,
    pub b_matcher: Matcher<*mut Node>,
    pub c_matcher: Matcher<*mut Node>,
    pub d_matcher: Matcher<*mut Node>,
}

impl IsQuadopMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).d_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).c_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).b_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).a_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        a_matcher: *const Matcher<*mut Node>,
        b_matcher: *const Matcher<*mut Node>,
        c_matcher: *const Matcher<*mut Node>,
        d_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            a_matcher: <Matcher<*mut Node>>::new_copy(a_matcher),
            b_matcher: <Matcher<*mut Node>>::new_copy(b_matcher),
            c_matcher: <Matcher<*mut Node>>::new_copy(c_matcher),
            d_matcher: <Matcher<*mut Node>>::new_copy(d_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_QUADOP_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose a (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).a_matcher.base, os);
        print_str(os, c") and b (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).b_matcher.base, os);
        print_str(os, c") and c (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).c_matcher.base, os);
        print_str(os, c") and d (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).d_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_4, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"a".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).a_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"b".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).b_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 2),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"c".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).c_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 3),
                {
                    <basic_string<i8>>::construct_with_s(t_4.p(), c"d".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                &raw const (*this).d_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsQuadopMatcherVtable {
    pub destroy: unsafe fn(*mut IsQuadopMatcher),
    pub delete: unsafe fn(*mut IsQuadopMatcher),
    pub describe_to: unsafe fn(*const IsQuadopMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsQuadopMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsQuadopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_QUADOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsQuadopMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsQuadopMatcherVtable {
        destroy: IsQuadopMatcher::destroy,
        delete: |p0| unsafe {
            IsQuadopMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsQuadopMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsQuadopMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTernopMatcher {
    pub base: TestNodeMatcher,
    pub lhs_matcher: Matcher<*mut Node>,
    pub mid_matcher: Matcher<*mut Node>,
    pub rhs_matcher: Matcher<*mut Node>,
}

impl IsTernopMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).rhs_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).mid_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).lhs_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        lhs_matcher: *const Matcher<*mut Node>,
        mid_matcher: *const Matcher<*mut Node>,
        rhs_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            lhs_matcher: <Matcher<*mut Node>>::new_copy(lhs_matcher),
            mid_matcher: <Matcher<*mut Node>>::new_copy(mid_matcher),
            rhs_matcher: <Matcher<*mut Node>>::new_copy(rhs_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_TERNOP_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose lhs (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).lhs_matcher.base, os);
        print_str(os, c") and mid (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).mid_matcher.base, os);
        print_str(os, c") and rhs (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).rhs_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"lhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).lhs_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"mid".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).mid_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 2),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"rhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).rhs_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTernopMatcherVtable {
    pub destroy: unsafe fn(*mut IsTernopMatcher),
    pub delete: unsafe fn(*mut IsTernopMatcher),
    pub describe_to: unsafe fn(*const IsTernopMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsTernopMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsTernopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_TERNOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsTernopMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsTernopMatcherVtable {
        destroy: IsTernopMatcher::destroy,
        delete: |p0| unsafe {
            IsTernopMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsTernopMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsTernopMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBinopMatcher {
    pub base: TestNodeMatcher,
    pub lhs_matcher: Matcher<*mut Node>,
    pub rhs_matcher: Matcher<*mut Node>,
}

impl IsBinopMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).rhs_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).lhs_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        lhs_matcher: *const Matcher<*mut Node>,
        rhs_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            lhs_matcher: <Matcher<*mut Node>>::new_copy(lhs_matcher),
            rhs_matcher: <Matcher<*mut Node>>::new_copy(rhs_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_BINOP_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose lhs (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).lhs_matcher.base, os);
        print_str(os, c") and rhs (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).rhs_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"lhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).lhs_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"rhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).rhs_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBinopMatcherVtable {
    pub destroy: unsafe fn(*mut IsBinopMatcher),
    pub delete: unsafe fn(*mut IsBinopMatcher),
    pub describe_to: unsafe fn(*const IsBinopMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsBinopMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsBinopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_BINOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsBinopMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsBinopMatcherVtable {
        destroy: IsBinopMatcher::destroy,
        delete: |p0| unsafe {
            IsBinopMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsBinopMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsBinopMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringConcatMatcher {
    pub base: TestNodeMatcher,
    pub length_matcher: Matcher<*mut Node>,
    pub lhs_matcher: Matcher<*mut Node>,
    pub rhs_matcher: Matcher<*mut Node>,
}

impl IsStringConcatMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).rhs_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).lhs_matcher);
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).length_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(
        length_matcher: *const Matcher<*mut Node>,
        lhs_matcher: *const Matcher<*mut Node>,
        rhs_matcher: *const Matcher<*mut Node>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::StringConcat),
            length_matcher: <Matcher<*mut Node>>::new_copy(length_matcher),
            lhs_matcher: <Matcher<*mut Node>>::new_copy(lhs_matcher),
            rhs_matcher: <Matcher<*mut Node>>::new_copy(rhs_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_STRING_CONCAT_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose length (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).length_matcher.base, os);
        print_str(os, c") and lhs (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).lhs_matcher.base, os);
        print_str(os, c") and rhs (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).rhs_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"length".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).length_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 1),
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"lhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                &raw const (*this).lhs_matcher,
                listener,
            )
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 2),
                {
                    <basic_string<i8>>::construct_with_s(t_3.p(), c"rhs".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                &raw const (*this).rhs_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringConcatMatcherVtable {
    pub destroy: unsafe fn(*mut IsStringConcatMatcher),
    pub delete: unsafe fn(*mut IsStringConcatMatcher),
    pub describe_to: unsafe fn(*const IsStringConcatMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsStringConcatMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsStringConcatMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_STRING_CONCAT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStringConcatMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsStringConcatMatcherVtable {
            destroy: IsStringConcatMatcher::destroy,
            delete: |p0| unsafe {
                IsStringConcatMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsStringConcatMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsStringConcatMatcher::match_and_explain,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnopMatcher {
    pub base: TestNodeMatcher,
    pub input_matcher: Matcher<*mut Node>,
}

impl IsUnopMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).input_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, input_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this =
            Self { base: TestNodeMatcher::new(opcode), input_matcher: <Matcher<*mut Node>>::new_copy(input_matcher) };
        *(&raw mut this as *mut *const rt::Table) = &raw const IS_UNOP_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        TestNodeMatcher::describe_to(this as *const TestNodeMatcher, os);
        print_str(os, c" whose input (".as_ptr());
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).input_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<*mut Node>(
                &NodeProperties::get_value_input(node, 0),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"input".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).input_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnopMatcherVtable {
    pub destroy: unsafe fn(*mut IsUnopMatcher),
    pub delete: unsafe fn(*mut IsUnopMatcher),
    pub describe_to: unsafe fn(*const IsUnopMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsUnopMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsUnopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_UNOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsUnopMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: IsUnopMatcherVtable {
        destroy: IsUnopMatcher::destroy,
        delete: |p0| unsafe {
            IsUnopMatcher::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: IsUnopMatcher::describe_to,
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: IsUnopMatcher::match_and_explain,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsParameterMatcher {
    pub base: TestNodeMatcher,
    pub index_matcher: Matcher<i32>,
}

impl IsParameterMatcher {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Matcher<i32>>::destroy_i32(&raw mut (*this).index_matcher);
        TestNodeMatcher::destroy(this as *mut TestNodeMatcher);
    }

    #[inline]
    pub unsafe fn new(index_matcher: *const Matcher<i32>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Parameter),
            index_matcher: <Matcher<i32>>::new_copy(index_matcher),
        };
        *(&raw mut this as *mut *const rt::Table) =
            &raw const IS_PARAMETER_MATCHER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"is a Parameter node with index(".as_ptr());
        <MatcherBase<i32>>::describe_to(&raw const (*this).index_matcher.base, os);
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, node: *mut Node, listener: *mut MatchResultListener) -> bool {
        rt::temp!(t, basic_string<i8>);
        TestNodeMatcher::match_and_explain(this as *const TestNodeMatcher, node, listener)
            && print_match_and_explain::<i32>(
                &parameter_index_of(Node::op(node)),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"index".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const (*this).index_matcher,
                listener,
            )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsParameterMatcherVtable {
    pub destroy: unsafe fn(*mut IsParameterMatcher),
    pub delete: unsafe fn(*mut IsParameterMatcher),
    pub describe_to: unsafe fn(*const IsParameterMatcher, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const IsParameterMatcher, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const IsParameterMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

pub static IS_PARAMETER_MATCHER_VTABLE: rt::Const<(rt::VTable<IsParameterMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IsParameterMatcherVtable {
            destroy: IsParameterMatcher::destroy,
            delete: |p0| unsafe {
                IsParameterMatcher::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: IsParameterMatcher::describe_to,
            describe_negation_to: |p0, p1| unsafe {
                MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
            },
            match_and_explain: IsParameterMatcher::match_and_explain,
        },
    },));

pub unsafe fn is_dead(ret: *mut Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcodeValue::Dead),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_unreachable(ret: *mut Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcodeValue::Unreachable),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_throw(ret: *mut Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcodeValue::Throw),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_start(ret: *mut Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcodeValue::Start),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_end(ret: *mut Matcher<*mut Node>, control0_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcodeValue::End, control0_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_end_with_control1_matcher(
    ret: *mut Matcher<*mut Node>,
    control0_matcher: *const Matcher<*mut Node>,
    control1_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl2Matcher>()) as *mut IsControl2Matcher,
            IsControl2Matcher::new(IrOpcodeValue::End, control0_matcher, control1_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_end_with_control1_matcher_and_control2_matcher(
    ret: *mut Matcher<*mut Node>,
    control0_matcher: *const Matcher<*mut Node>,
    control1_matcher: *const Matcher<*mut Node>,
    control2_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl3Matcher>()) as *mut IsControl3Matcher,
            IsControl3Matcher::new(IrOpcodeValue::End, control0_matcher, control1_matcher, control2_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_branch(
    ret: *mut Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBranchMatcher>()) as *mut IsBranchMatcher,
            IsBranchMatcher::new(value_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_merge(
    ret: *mut Matcher<*mut Node>,
    control0_matcher: *const Matcher<*mut Node>,
    control1_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl2Matcher>()) as *mut IsControl2Matcher,
            IsControl2Matcher::new(IrOpcodeValue::Merge, control0_matcher, control1_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_merge_with_control2_matcher(
    ret: *mut Matcher<*mut Node>,
    control0_matcher: *const Matcher<*mut Node>,
    control1_matcher: *const Matcher<*mut Node>,
    control2_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl3Matcher>()) as *mut IsControl3Matcher,
            IsControl3Matcher::new(IrOpcodeValue::Merge, control0_matcher, control1_matcher, control2_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_loop(
    ret: *mut Matcher<*mut Node>,
    control0_matcher: *const Matcher<*mut Node>,
    control1_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl2Matcher>()) as *mut IsControl2Matcher,
            IsControl2Matcher::new(IrOpcodeValue::Loop, control0_matcher, control1_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_loop_with_control2_matcher(
    ret: *mut Matcher<*mut Node>,
    control0_matcher: *const Matcher<*mut Node>,
    control1_matcher: *const Matcher<*mut Node>,
    control2_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl3Matcher>()) as *mut IsControl3Matcher,
            IsControl3Matcher::new(IrOpcodeValue::Loop, control0_matcher, control1_matcher, control2_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_loop_exit_value(
    ret: *mut Matcher<*mut Node>,
    rep_matcher: *mut Matcher<MachineRepresentation>,
    value_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsLoopExitValueMatcher>()) as *mut IsLoopExitValueMatcher,
            IsLoopExitValueMatcher::new(rep_matcher, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_if_true(ret: *mut Matcher<*mut Node>, control_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcodeValue::IfTrue, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_if_false(ret: *mut Matcher<*mut Node>, control_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcodeValue::IfFalse, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_if_success(ret: *mut Matcher<*mut Node>, control_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcodeValue::IfSuccess, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_switch(
    ret: *mut Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsSwitchMatcher>()) as *mut IsSwitchMatcher,
            IsSwitchMatcher::new(value_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_if_value(
    ret: *mut Matcher<*mut Node>,
    value_matcher: *const Matcher<IfValueParameters>,
    control_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsIfValueMatcher>()) as *mut IsIfValueMatcher,
            IsIfValueMatcher::new(value_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_if_default(ret: *mut Matcher<*mut Node>, control_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()) as *mut IsControl1Matcher,
            IsControl1Matcher::new(IrOpcodeValue::IfDefault, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_begin_region(ret: *mut Matcher<*mut Node>, effect_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBeginRegionMatcher>()) as *mut IsBeginRegionMatcher,
            IsBeginRegionMatcher::new(effect_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_finish_region(
    ret: *mut Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsFinishRegionMatcher>()) as *mut IsFinishRegionMatcher,
            IsFinishRegionMatcher::new(value_matcher, effect_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_return(
    ret: *mut Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsReturnMatcher>()) as *mut IsReturnMatcher;
    IsReturnMatcher::construct(p, value_matcher, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_return2(
    ret: *mut Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsReturnMatcher>()) as *mut IsReturnMatcher,
            IsReturnMatcher::new(value_matcher, value2_matcher, effect_matcher, control_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_terminate(
    ret: *mut Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsTerminateMatcher>()) as *mut IsTerminateMatcher,
            IsTerminateMatcher::new(effect_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_type_guard(
    ret: *mut Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsTypeGuardMatcher>()) as *mut IsTypeGuardMatcher,
            IsTypeGuardMatcher::new(value_matcher, control_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_external_constant(ret: *mut Matcher<*mut Node>, value_matcher: *const Matcher<ExternalReference>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcherVtable<ExternalReference>>())
                as *mut IsConstantMatcherVtable<ExternalReference>,
            IsConstantMatcherVtable::<ExternalReference>::new(IrOpcodeValue::ExternalConstant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_heap_constant(ret: *mut Matcher<*mut Node>, value: Handle<HeapObject>) {
    {
        rt::temp!(t, Matcher<Handle<HeapObject>>);
        make_matcher::<*mut Node>(
            ret,
            &raw const (*rt::new_at(
                rt::operator_new(size_of::<IsConstantMatcherVtable<Handle<HeapObject>>>())
                    as *mut IsConstantMatcherVtable<Handle<HeapObject>>,
                IsConstantMatcherVtable::<Handle<HeapObject>>::new(IrOpcodeValue::HeapConstant, {
                    <Matcher<Handle<HeapObject>>>::construct_from_value(t.p(), value);
                    t.live()
                }),
            ))
            .base
            .base,
        );
    }
}

pub unsafe fn is_int32_constant(ret: *mut Matcher<*mut Node>, value_matcher: *const Matcher<i32>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcherVtable<i32>>()) as *mut IsConstantMatcherVtable<i32>,
            IsConstantMatcherVtable::<i32>::new(IrOpcodeValue::Int32Constant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int64_constant(ret: *mut Matcher<*mut Node>, value_matcher: *const Matcher<isize>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcherVtable<isize>>()) as *mut IsConstantMatcherVtable<isize>,
            IsConstantMatcherVtable::<isize>::new(IrOpcodeValue::Int64Constant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float32_constant(ret: *mut Matcher<*mut Node>, value_matcher: *const Matcher<f32>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcherVtable<f32>>()) as *mut IsConstantMatcherVtable<f32>,
            IsConstantMatcherVtable::<f32>::new(IrOpcodeValue::Float32Constant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_constant(ret: *mut Matcher<*mut Node>, value_matcher: *const Matcher<f64>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsFloat64ConstantMatcher>()) as *mut IsFloat64ConstantMatcher,
            IsFloat64ConstantMatcher::new(IrOpcodeValue::Float64Constant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_constant(ret: *mut Matcher<*mut Node>, value_matcher: *const Matcher<f64>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcherVtable<f64>>()) as *mut IsConstantMatcherVtable<f64>,
            IsConstantMatcherVtable::<f64>::new(IrOpcodeValue::NumberConstant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_pointer_constant(ret: *mut Matcher<*mut Node>, value_matcher: *const Matcher<isize>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcherVtable<isize>>()) as *mut IsConstantMatcherVtable<isize>,
            IsConstantMatcherVtable::<isize>::new(IrOpcodeValue::PointerConstant, value_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_select(
    ret: *mut Matcher<*mut Node>,
    type_matcher: *const Matcher<MachineRepresentation>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsSelectMatcher>()) as *mut IsSelectMatcher,
            IsSelectMatcher::new(type_matcher, value0_matcher, value1_matcher, value2_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_phi(
    ret: *mut Matcher<*mut Node>,
    type_matcher: *const Matcher<MachineRepresentation>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    merge_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsPhiMatcher>()) as *mut IsPhiMatcher,
            IsPhiMatcher::new(type_matcher, value0_matcher, value1_matcher, merge_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_phi_with_merge_matcher(
    ret: *mut Matcher<*mut Node>,
    type_matcher: *const Matcher<MachineRepresentation>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    merge_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsPhi2Matcher>()) as *mut IsPhi2Matcher;
    IsPhi2Matcher::construct(p, type_matcher, value0_matcher, value1_matcher, value2_matcher, merge_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_effect_phi(
    ret: *mut Matcher<*mut Node>,
    effect0_matcher: *const Matcher<*mut Node>,
    effect1_matcher: *const Matcher<*mut Node>,
    merge_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsEffectPhiMatcher>()) as *mut IsEffectPhiMatcher,
            IsEffectPhiMatcher::new(effect0_matcher, effect1_matcher, merge_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_projection(
    ret: *mut Matcher<*mut Node>,
    index_matcher: *const Matcher<usize>,
    base_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsProjectionMatcher>()) as *mut IsProjectionMatcher,
            IsProjectionMatcher::new(index_matcher, base_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_call(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    let p = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_call_with_control_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    let p = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_call_with_effect_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    let p = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_call_with_value3_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    value3_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value3_matcher);
    let p = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_call_with_value3_matcher_and_control_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    value3_matcher: *const Matcher<*mut Node>,
    value4_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value3_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value4_matcher);
    let p = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_call_with_value3_matcher_and_effect_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    value3_matcher: *const Matcher<*mut Node>,
    value4_matcher: *const Matcher<*mut Node>,
    value5_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value3_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value4_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value5_matcher);
    let p = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_call_with_value3_matcher_and_value6_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    value3_matcher: *const Matcher<*mut Node>,
    value4_matcher: *const Matcher<*mut Node>,
    value5_matcher: *const Matcher<*mut Node>,
    value6_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value3_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value4_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value5_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value6_matcher);
    let p = rt::operator_new(size_of::<IsCallMatcher>()) as *mut IsCallMatcher;
    IsCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_tail_call(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    let p = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_tail_call_with_control_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    let p = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_tail_call_with_effect_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    value3_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value3_matcher);
    let p = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_tail_call_with_value4_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    value3_matcher: *const Matcher<*mut Node>,
    value4_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value3_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value4_matcher);
    let p = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_tail_call_with_value4_matcher_and_control_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    value3_matcher: *const Matcher<*mut Node>,
    value4_matcher: *const Matcher<*mut Node>,
    value5_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value3_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value4_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value5_matcher);
    let p = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_tail_call_with_value4_matcher_and_effect_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    value3_matcher: *const Matcher<*mut Node>,
    value4_matcher: *const Matcher<*mut Node>,
    value5_matcher: *const Matcher<*mut Node>,
    value6_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value3_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value4_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value5_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value6_matcher);
    let p = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_tail_call_with_value4_matcher_and_value7_matcher(
    ret: *mut Matcher<*mut Node>,
    descriptor_matcher: *const Matcher<*const CallDescriptor>,
    value0_matcher: *const Matcher<*mut Node>,
    value1_matcher: *const Matcher<*mut Node>,
    value2_matcher: *const Matcher<*mut Node>,
    value3_matcher: *const Matcher<*mut Node>,
    value4_matcher: *const Matcher<*mut Node>,
    value5_matcher: *const Matcher<*mut Node>,
    value6_matcher: *const Matcher<*mut Node>,
    value7_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    rt::scoped!(VectorNodePtrMatcherAllocator, value_matchers = VectorNodePtrMatcherAllocator::new());
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value0_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value1_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value2_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value3_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value4_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value5_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value6_matcher);
    VectorNodePtrMatcherAllocator::push_back_node(&raw mut value_matchers, value7_matcher);
    let p = rt::operator_new(size_of::<IsTailCallMatcher>()) as *mut IsTailCallMatcher;
    IsTailCallMatcher::construct(p, descriptor_matcher, &raw const value_matchers, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_additive_safe_integer_add(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_additive_safe_integer_subtract(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_add(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberAdd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_bitwise_and(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberBitwiseAnd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_bitwise_or(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberBitwiseOr,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_bitwise_xor(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberBitwiseXor,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_divide(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberDivide,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_modulus(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberModulus,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_multiply(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberMultiply,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_pow(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberPow,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_shift_left(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberShiftLeft,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_shift_right(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberShiftRight,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_shift_right_logical(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberShiftRightLogical,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_subtract(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberSubtract,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_small_integer_add(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeSmallIntegerAdd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_small_integer_subtract(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeSmallIntegerSubtract,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_equal(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberEqual,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_less_than(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberLessThan,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_speculative_number_less_than_or_equal(
    ret: *mut Matcher<*mut Node>,
    hint_matcher: *const Matcher<NumberOperationHint>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()) as *mut IsSpeculativeBinopMatcher;
    IsSpeculativeBinopMatcher::construct(
        p,
        IrOpcodeValue::SpeculativeNumberLessThanOrEqual,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_string_concat(
    ret: *mut Matcher<*mut Node>,
    length_matcher: *const Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsStringConcatMatcher>()) as *mut IsStringConcatMatcher,
            IsStringConcatMatcher::new(length_matcher, lhs_matcher, rhs_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_allocate(
    ret: *mut Matcher<*mut Node>,
    size_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsAllocateMatcher>()) as *mut IsAllocateMatcher,
            IsAllocateMatcher::new(size_matcher, effect_matcher, control_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_load_field(
    ret: *mut Matcher<*mut Node>,
    access_matcher: *const Matcher<FieldAccess>,
    base_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsLoadFieldMatcher>()) as *mut IsLoadFieldMatcher,
            IsLoadFieldMatcher::new(access_matcher, base_matcher, effect_matcher, control_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_store_field(
    ret: *mut Matcher<*mut Node>,
    access_matcher: *const Matcher<FieldAccess>,
    base_matcher: *const Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsStoreFieldMatcher>()) as *mut IsStoreFieldMatcher;
    IsStoreFieldMatcher::construct(p, access_matcher, base_matcher, value_matcher, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_load_element(
    ret: *mut Matcher<*mut Node>,
    access_matcher: *const Matcher<ElementAccess>,
    base_matcher: *const Matcher<*mut Node>,
    index_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsLoadElementMatcher>()) as *mut IsLoadElementMatcher;
    IsLoadElementMatcher::construct(p, access_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_store_element(
    ret: *mut Matcher<*mut Node>,
    access_matcher: *const Matcher<ElementAccess>,
    base_matcher: *const Matcher<*mut Node>,
    index_matcher: *const Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsStoreElementMatcher>()) as *mut IsStoreElementMatcher;
    IsStoreElementMatcher::construct(
        p,
        access_matcher,
        base_matcher,
        index_matcher,
        value_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_load(
    ret: *mut Matcher<*mut Node>,
    rep_matcher: *const Matcher<MachineType>,
    base_matcher: *const Matcher<*mut Node>,
    index_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsLoadMatcher>()) as *mut IsLoadMatcher;
    IsLoadMatcher::construct(p, rep_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_unaligned_load(
    ret: *mut Matcher<*mut Node>,
    rep_matcher: *const Matcher<MachineType>,
    base_matcher: *const Matcher<*mut Node>,
    index_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsUnalignedLoadMatcher>()) as *mut IsUnalignedLoadMatcher;
    IsUnalignedLoadMatcher::construct(p, rep_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_load_from_object(
    ret: *mut Matcher<*mut Node>,
    rep_matcher: *const Matcher<MachineType>,
    base_matcher: *const Matcher<*mut Node>,
    index_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsLoadFromObjectMatcher>()) as *mut IsLoadFromObjectMatcher;
    IsLoadFromObjectMatcher::construct(p, rep_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_load_immutable(
    ret: *mut Matcher<*mut Node>,
    rep_matcher: *const Matcher<MachineType>,
    base_matcher: *const Matcher<*mut Node>,
    index_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsLoadImmutableMatcher>()) as *mut IsLoadImmutableMatcher,
            IsLoadImmutableMatcher::new(rep_matcher, base_matcher, index_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_store(
    ret: *mut Matcher<*mut Node>,
    rep_matcher: *const Matcher<StoreRepresentation>,
    base_matcher: *const Matcher<*mut Node>,
    index_matcher: *const Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsStoreMatcher>()) as *mut IsStoreMatcher;
    IsStoreMatcher::construct(
        p,
        rep_matcher,
        base_matcher,
        index_matcher,
        value_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_unaligned_store(
    ret: *mut Matcher<*mut Node>,
    rep_matcher: *const Matcher<MachineRepresentation>,
    base_matcher: *const Matcher<*mut Node>,
    index_matcher: *const Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsUnalignedStoreMatcher>()) as *mut IsUnalignedStoreMatcher;
    IsUnalignedStoreMatcher::construct(
        p,
        rep_matcher,
        base_matcher,
        index_matcher,
        value_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_store_to_object(
    ret: *mut Matcher<*mut Node>,
    rep_matcher: *const Matcher<ObjectAccess>,
    base_matcher: *const Matcher<*mut Node>,
    index_matcher: *const Matcher<*mut Node>,
    value_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    let p = rt::operator_new(size_of::<IsStoreToObjectMatcher>()) as *mut IsStoreToObjectMatcher;
    IsStoreToObjectMatcher::construct(
        p,
        rep_matcher,
        base_matcher,
        index_matcher,
        value_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher::<*mut Node>(ret, p as *const MatcherInterfaceVtable<*mut Node>);
}

pub unsafe fn is_stack_slot(ret: *mut Matcher<*mut Node>, rep_matcher: *const Matcher<StackSlotRepresentation>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsStackSlotMatcher>()) as *mut IsStackSlotMatcher,
            IsStackSlotMatcher::new(rep_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_to_number(
    ret: *mut Matcher<*mut Node>,
    base_matcher: *const Matcher<*mut Node>,
    context_matcher: *const Matcher<*mut Node>,
    effect_matcher: *const Matcher<*mut Node>,
    control_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsToNumberMatcher>()) as *mut IsToNumberMatcher,
            IsToNumberMatcher::new(base_matcher, context_matcher, effect_matcher, control_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_load_context_no_cell(
    ret: *mut Matcher<*mut Node>,
    access_matcher: *const Matcher<ContextAccess>,
    context_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsLoadContextNoCellMatcher>()) as *mut IsLoadContextNoCellMatcher,
            IsLoadContextNoCellMatcher::new(access_matcher, context_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_parameter(ret: *mut Matcher<*mut Node>, index_matcher: *mut Matcher<i32>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsParameterMatcher>()) as *mut IsParameterMatcher,
            IsParameterMatcher::new(index_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_load_frame_pointer(ret: *mut Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcodeValue::LoadFramePointer),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_load_parent_frame_pointer(ret: *mut Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()) as *mut TestNodeMatcher,
            TestNodeMatcher::new(IrOpcodeValue::LoadParentFramePointer),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_int32_pair_add(
    ret: *mut Matcher<*mut Node>,
    a_matcher: *const Matcher<*mut Node>,
    b_matcher: *const Matcher<*mut Node>,
    c_matcher: *const Matcher<*mut Node>,
    d_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsQuadopMatcher>()) as *mut IsQuadopMatcher,
            IsQuadopMatcher::new(IrOpcodeValue::Int32PairAdd, a_matcher, b_matcher, c_matcher, d_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_int32_pair_sub(
    ret: *mut Matcher<*mut Node>,
    a_matcher: *const Matcher<*mut Node>,
    b_matcher: *const Matcher<*mut Node>,
    c_matcher: *const Matcher<*mut Node>,
    d_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsQuadopMatcher>()) as *mut IsQuadopMatcher,
            IsQuadopMatcher::new(IrOpcodeValue::Int32PairSub, a_matcher, b_matcher, c_matcher, d_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_int32_pair_mul(
    ret: *mut Matcher<*mut Node>,
    a_matcher: *const Matcher<*mut Node>,
    b_matcher: *const Matcher<*mut Node>,
    c_matcher: *const Matcher<*mut Node>,
    d_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsQuadopMatcher>()) as *mut IsQuadopMatcher,
            IsQuadopMatcher::new(IrOpcodeValue::Int32PairMul, a_matcher, b_matcher, c_matcher, d_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_word32_pair_shl(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    mid_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTernopMatcher>()) as *mut IsTernopMatcher,
            IsTernopMatcher::new(IrOpcodeValue::Word32PairShl, lhs_matcher, mid_matcher, rhs_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_word32_pair_shr(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    mid_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTernopMatcher>()) as *mut IsTernopMatcher,
            IsTernopMatcher::new(IrOpcodeValue::Word32PairShr, lhs_matcher, mid_matcher, rhs_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_word32_pair_sar(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    mid_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTernopMatcher>()) as *mut IsTernopMatcher,
            IsTernopMatcher::new(IrOpcodeValue::Word32PairSar, lhs_matcher, mid_matcher, rhs_matcher),
        ) as *const MatcherInterfaceVtable<*mut Node>,
    );
}

pub unsafe fn is_number_equal(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberEqual, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_less_than(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberLessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_subtract(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberSubtract, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_multiply(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberMultiply, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_shift_left(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberShiftLeft, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_shift_right(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberShiftRight, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_shift_right_logical(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberShiftRightLogical, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_imul(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberImul, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_atan2(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberAtan2, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_max(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberMax, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_min(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberMin, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_pow(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::NumberPow, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_reference_equal(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::ReferenceEqual, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_and(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word32And, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_or(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word32Or, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_xor(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word32Xor, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_sar(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word32Sar, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_shl(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word32Shl, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_shr(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word32Shr, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_ror(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word32Ror, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_equal(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word32Equal, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word64_and(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word64And, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word64_or(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word64Or, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word64_xor(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word64Xor, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word64_sar(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word64Sar, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word64_shl(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word64Shl, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word64_shr(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word64Shr, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word64_equal(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Word64Equal, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int32_add_with_overflow(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int32AddWithOverflow, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int32_sub_with_overflow(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int32SubWithOverflow, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int32_add(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int32Add, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int32_div(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int32Div, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int32_sub(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int32Sub, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int32_mul(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int32Mul, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int32_mul_high(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int32MulHigh, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int32_less_than(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int32LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_uint32_less_than(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Uint32LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_uint32_less_than_or_equal(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Uint32LessThanOrEqual, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int64_add(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int64Add, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int64_div(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int64Div, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int64_sub(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int64Sub, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int64_mul(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int64Mul, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int64_mul_high(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int64MulHigh, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_int64_less_than(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Int64LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_uint64_less_than(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Uint64LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_js_add(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::JSAdd, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_js_parse_int(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::JSParseInt, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float32_equal(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float32Equal, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float32_less_than(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float32LessThan, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float32_less_than_or_equal(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float32LessThanOrEqual, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_max(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float64Max, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_min(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float64Min, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_add(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float64Add, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_sub(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float64Sub, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_mul(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float64Mul, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_insert_low_word32(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float64InsertLowWord32, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_insert_high_word32(
    ret: *mut Matcher<*mut Node>,
    lhs_matcher: *const Matcher<*mut Node>,
    rhs_matcher: *const Matcher<*mut Node>,
) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()) as *mut IsBinopMatcher,
            IsBinopMatcher::new(IrOpcodeValue::Float64InsertHighWord32, lhs_matcher, rhs_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_boolean_not(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::BooleanNot, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_bitcast_word_to_tagged(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::BitcastWordToTagged, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_truncate_float64_to_word32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::TruncateFloat64ToWord32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_change_float64_to_int32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ChangeFloat64ToInt32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_change_float64_to_uint32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ChangeFloat64ToUint32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_change_int32_to_float64(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ChangeInt32ToFloat64, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_change_int32_to_int64(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ChangeInt32ToInt64, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_change_uint32_to_float64(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ChangeUint32ToFloat64, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_change_uint32_to_uint64(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ChangeUint32ToUint64, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_truncate_float64_to_float32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::TruncateFloat64ToFloat32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_truncate_int64_to_int32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::TruncateInt64ToInt32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float32_abs(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float32Abs, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float32_neg(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float32Neg, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_abs(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float64Abs, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_neg(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float64Neg, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_sqrt(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float64Sqrt, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_round_down(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float64RoundDown, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_round_truncate(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float64RoundTruncate, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_round_ties_away(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float64RoundTiesAway, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_extract_low_word32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float64ExtractLowWord32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_float64_extract_high_word32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Float64ExtractHighWord32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_abs(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberAbs, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_acos(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberAcos, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_acosh(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberAcosh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_asin(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberAsin, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_asinh(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberAsinh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_atan(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberAtan, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_atanh(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberAtanh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_ceil(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberCeil, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_clz32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberClz32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_cbrt(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberCbrt, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_cos(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberCos, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_cosh(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberCosh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_exp(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberExp, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_expm1(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberExpm1, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_floor(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberFloor, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_fround(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberFround, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_log(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberLog, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_log1p(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberLog1p, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_log10(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberLog10, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_log2(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberLog2, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_round(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberRound, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_sign(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberSign, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_sin(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberSin, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_sinh(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberSinh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_sqrt(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberSqrt, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_tan(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberTan, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_tanh(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberTanh, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_trunc(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberTrunc, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_to_boolean(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberToBoolean, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_to_int32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberToInt32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_to_uint32(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberToUint32, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_plain_primitive_to_number(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::PlainPrimitiveToNumber, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_object_is_finite_number(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsFiniteNumber, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_is_finite(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberIsFinite, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_object_is_integer(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsInteger, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_object_is_safe_integer(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsSafeInteger, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_object_is_nan(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsNaN, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_number_is_nan(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::NumberIsNaN, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_object_is_receiver(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsReceiver, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_object_is_smi(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsSmi, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_object_is_undetectable(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsUndetectable, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_string_from_single_char_code(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::StringFromSingleCharCode, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_string_length(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::StringLength, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_clz(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Word32Clz, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_ctz(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Word32Ctz, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_popcnt(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Word32Popcnt, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_word32_reverse_bytes(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::Word32ReverseBytes, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_speculative_to_number(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::SpeculativeToNumber, input_matcher),
        ))
        .base
        .base,
    );
}

/// Special-case Bitcast operators which are disabled when ENABLE_VERIFY_CSA is
/// not enabled.
pub unsafe fn is_bitcast_tagged_to_word(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::BitcastTaggedToWord, input_matcher),
        ))
        .base
        .base,
    );
}

pub unsafe fn is_bitcast_word_to_tagged_signed(ret: *mut Matcher<*mut Node>, input_matcher: *const Matcher<*mut Node>) {
    make_matcher::<*mut Node>(
        ret,
        &raw const (*rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()) as *mut IsUnopMatcher,
            IsUnopMatcher::new(IrOpcodeValue::BitcastWordToTaggedSigned, input_matcher),
        ))
        .base
        .base,
    );
}
