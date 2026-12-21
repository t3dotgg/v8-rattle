// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-test-utils.cc, test/unittests/compiler/node-test-utils.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::ostringstream;
use crate::lib::string::{eq_str, string};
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
use crate::src::compiler::operator::{OpEqualTo, OpHash, op_parameter};
use crate::src::compiler::simplified_operator::{
    ElementAccess, FieldAccess, NumberOperationHint, ObjectAccess, element_access_of, field_access_of,
    number_operation_hint_of, object_access_of,
};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::objects::heap_object::HeapObject;
use crate::src::utils::boxed_float::Float64;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{AnythingMatcher, N__STATIC};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Destroy, MatchResultListener, Matcher, MatcherBase, MatcherDescriberInterface, MatcherInterface, make_matcher,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::VectorNodeMatcher;
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::StringMatchResultListener;
use rt::{Place as _, Ptr, Text as _};

/// Helpers
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_int_ptr_constant(ret: Ptr<Matcher<Ptr<Node>>>, value: isize) {
    if SYSTEM_POINTER_SIZE == 8 {
        rt::object!(Matcher<isize>, t = <Matcher<isize>>::construct_from_value(value));
        is_int64_constant(ret, t);
    } else {
        rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(value as i32));
        is_int32_constant(ret, t);
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_int_ptr_add(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    if SYSTEM_POINTER_SIZE == 8 {
        is_int64_add(ret, lhs_matcher, rhs_matcher);
    } else {
        is_int32_add(ret, lhs_matcher, rhs_matcher);
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_word_shl(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    if SYSTEM_POINTER_SIZE == 8 {
        is_word64_shl(ret, lhs_matcher, rhs_matcher);
    } else {
        is_word32_shl(ret, lhs_matcher, rhs_matcher);
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_change_int32_to_int_ptr(ret: Ptr<Matcher<Ptr<Node>>>, matcher: Ptr<Matcher<Ptr<Node>>>) {
    if SYSTEM_POINTER_SIZE == 8 {
        is_change_int32_to_int64(ret, matcher);
    } else {
        *ret.m() = <Matcher<Ptr<Node>>>::new_copy(matcher);
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_change_uint32_to_word(ret: Ptr<Matcher<Ptr<Node>>>, matcher: Ptr<Matcher<Ptr<Node>>>) {
    if SYSTEM_POINTER_SIZE == 8 {
        is_change_uint32_to_uint64(ret, matcher);
    } else {
        *ret.m() = <Matcher<Ptr<Node>>>::new_copy(matcher);
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn eq(lhs: Ptr<DirectHandle<HeapObject>>, rhs: Ptr<DirectHandle<HeapObject>>) -> bool {
    lhs.is_identical_to_direct_handle(*rhs)
}

#[cfg(feature = "unittests")]
pub unsafe fn print_match_and_explain<T: Copy>(
    value: Ptr<T>,
    value_name: Ptr<string>,
    value_matcher: Ptr<Matcher<T>>,
    listener: Ptr<MatchResultListener>,
) -> bool
where
    MatchResultListener: Shl<T>,
{
    rt::object!(value_listener = StringMatchResultListener::construct());
    if !value_matcher.match_and_explain(value, value_listener.cast()) {
        <MatchResultListener as Shl<T>>::shl(
            &listener
                .shl_i8::<7>(Ptr::new(rt::literal(b"whose \0")))
                .shl_string(value_name)
                .shl_i8::<2>(Ptr::new(rt::literal(b" \0"))),
            value,
        )
        .shl_i8::<15>(Ptr::new(rt::literal(b" doesn't match\0")));
        if {
            rt::object!(string, t = value_listener.str());
            !eq_str(t, Ptr::new(rt::EMPTY.as_ptr()))
        } {
            rt::temp!(t, string);
            listener.shl_i8::<3>(Ptr::new(rt::literal(b", \0"))).shl_string({
                value_listener.str(t.p());
                t.live()
            });
        }
        return false;
    }
    true
}

pub trait Shl<T>: Sized {
    unsafe fn shl(&self, x: Ptr<T>) -> Ptr<MatchResultListener>;
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNodeMatcher {
    pub base: MatcherInterface<Ptr<Node>>,
    pub opcode: IrOpcodeValue,
}

#[cfg(feature = "unittests")]
rt::derives!(TestNodeMatcher, base: MatcherInterface<Ptr<Node>>);

#[cfg(feature = "unittests")]
impl TestNodeMatcher {
    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<Ptr<Node>>::destroy(self); }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue) -> Self {
        let mut this = Self { base: MatcherInterface::<Ptr<Node>>::new_node(), opcode };
        this.vptr = Ptr::new(rt::table!(TEST_NODE_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(print_str(print_str(os, c"is a ".p()), IrOpcode::mnemonic(self.opcode)), c" node".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        if node.is_null() {
            listener.shl_i8::<14>(Ptr::new(rt::literal(b"which is NULL\0")));
            return false;
        }
        if node.opcode() != self.opcode {
            listener
                .shl_i8::<17>(Ptr::new(rt::literal(b"whose opcode is \0")))
                .shl_3(Ptr::to(&mut IrOpcode::mnemonic(node.opcode())))
                .shl_i8::<23>(Ptr::new(rt::literal(b" but should have been \0")))
                .shl_3(Ptr::to(&mut IrOpcode::mnemonic(self.opcode)));
            return false;
        }
        true
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestNodeMatcherVtable {
    pub destroy: unsafe fn(*mut TestNodeMatcher),
    pub delete: unsafe fn(*mut TestNodeMatcher),
    pub describe_to: unsafe fn(*const TestNodeMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const TestNodeMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const TestNodeMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static TEST_NODE_MATCHER_VTABLE: rt::Const<(rt::VTable<TestNodeMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestNodeMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBranchMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsBranchMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsBranchMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.value_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(value_matcher: Ptr<Matcher<Ptr<Node>>>, control_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Branch),
            value_matcher: <Matcher<Ptr<Node>>>::new_copy(value_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_BRANCH_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_2.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBranchMatcherVtable {
    pub destroy: unsafe fn(*mut IsBranchMatcher),
    pub delete: unsafe fn(*mut IsBranchMatcher),
    pub describe_to: unsafe fn(*const IsBranchMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsBranchMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsBranchMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_BRANCH_MATCHER_VTABLE: rt::Const<(rt::VTable<IsBranchMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsBranchMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoopExitValueMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineRepresentation>,
    pub value_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsLoopExitValueMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsLoopExitValueMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.value_matcher.destroy();
        self.rep_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        rep_matcher: Ptr<Matcher<MachineRepresentation>>,
        value_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::LoopExitValue),
            rep_matcher: <Matcher<MachineRepresentation>>::new_copy(rep_matcher),
            value_matcher: <Matcher<Ptr<Node>>>::new_copy(value_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_LOOP_EXIT_VALUE_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c") whose rep (".p());
        self.rep_matcher.describe_to(os);
        print_str(os, c" and value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut loop_exit_value_representation_of(node.op())),
                {
                    *t.p().m() = string::with_value(c"representation".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.rep_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                    {
                        *t_2.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.value_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoopExitValueMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoopExitValueMatcher),
    pub delete: unsafe fn(*mut IsLoopExitValueMatcher),
    pub describe_to: unsafe fn(*const IsLoopExitValueMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsLoopExitValueMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsLoopExitValueMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_LOOP_EXIT_VALUE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoopExitValueMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsLoopExitValueMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSwitchMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsSwitchMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsSwitchMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.value_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(value_matcher: Ptr<Matcher<Ptr<Node>>>, control_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Switch),
            value_matcher: <Matcher<Ptr<Node>>>::new_copy(value_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_SWITCH_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_2.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSwitchMatcherVtable {
    pub destroy: unsafe fn(*mut IsSwitchMatcher),
    pub delete: unsafe fn(*mut IsSwitchMatcher),
    pub describe_to: unsafe fn(*const IsSwitchMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsSwitchMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsSwitchMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_SWITCH_MATCHER_VTABLE: rt::Const<(rt::VTable<IsSwitchMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsSwitchMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsIfValueMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<IfValueParameters>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsIfValueMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsIfValueMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.value_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: Ptr<Matcher<IfValueParameters>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::IfValue),
            value_matcher: <Matcher<IfValueParameters>>::new_copy(value_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_IF_VALUE_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                if_value_parameters_of(node.op()),
                {
                    *t.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_2.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsIfValueMatcherVtable {
    pub destroy: unsafe fn(*mut IsIfValueMatcher),
    pub delete: unsafe fn(*mut IsIfValueMatcher),
    pub describe_to: unsafe fn(*const IsIfValueMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsIfValueMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsIfValueMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_IF_VALUE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsIfValueMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsIfValueMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl1Matcher {
    pub base: TestNodeMatcher,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsControl1Matcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsControl1Matcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, control_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CONTROL1_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                Ptr::to(&mut rt::scoped(string::with_value(c"control".p(), rt::zeroed!(allocator<i8>))).0),
                self.control_matcher.p(),
                listener,
            )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl1MatcherVtable {
    pub destroy: unsafe fn(*mut IsControl1Matcher),
    pub delete: unsafe fn(*mut IsControl1Matcher),
    pub describe_to: unsafe fn(*const IsControl1Matcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsControl1Matcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsControl1Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_CONTROL1_MATCHER_VTABLE: rt::Const<(rt::VTable<IsControl1MatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsControl1MatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl2Matcher {
    pub base: TestNodeMatcher,
    pub control0_matcher: Matcher<Ptr<Node>>,
    pub control1_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsControl2Matcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsControl2Matcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control1_matcher.destroy();
        self.control0_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        control0_matcher: Ptr<Matcher<Ptr<Node>>>,
        control1_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            control0_matcher: <Matcher<Ptr<Node>>>::new_copy(control0_matcher),
            control1_matcher: <Matcher<Ptr<Node>>>::new_copy(control1_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CONTROL2_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose control0 (".p());
        self.control0_matcher.describe_to(os);
        print_str(os, c") and control1 (".p());
        self.control1_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"control0".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.control0_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 1)),
                    {
                        *t_2.p().m() = string::with_value(c"control1".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.control1_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl2MatcherVtable {
    pub destroy: unsafe fn(*mut IsControl2Matcher),
    pub delete: unsafe fn(*mut IsControl2Matcher),
    pub describe_to: unsafe fn(*const IsControl2Matcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsControl2Matcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsControl2Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_CONTROL2_MATCHER_VTABLE: rt::Const<(rt::VTable<IsControl2MatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsControl2MatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl3Matcher {
    pub base: TestNodeMatcher,
    pub control0_matcher: Matcher<Ptr<Node>>,
    pub control1_matcher: Matcher<Ptr<Node>>,
    pub control2_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsControl3Matcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsControl3Matcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control2_matcher.destroy();
        self.control1_matcher.destroy();
        self.control0_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        control0_matcher: Ptr<Matcher<Ptr<Node>>>,
        control1_matcher: Ptr<Matcher<Ptr<Node>>>,
        control2_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            control0_matcher: <Matcher<Ptr<Node>>>::new_copy(control0_matcher),
            control1_matcher: <Matcher<Ptr<Node>>>::new_copy(control1_matcher),
            control2_matcher: <Matcher<Ptr<Node>>>::new_copy(control2_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CONTROL3_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose control0 (".p());
        self.control0_matcher.describe_to(os);
        print_str(os, c") and control1 (".p());
        self.control1_matcher.describe_to(os);
        print_str(os, c") and control2 (".p());
        self.control2_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"control0".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.control0_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_control_input(node, 1)),
                {
                    *t_2.p().m() = string::with_value(c"control1".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.control1_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_3, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 2)),
                    {
                        *t_3.p().m() = string::with_value(c"control2".p(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    self.control2_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsControl3MatcherVtable {
    pub destroy: unsafe fn(*mut IsControl3Matcher),
    pub delete: unsafe fn(*mut IsControl3Matcher),
    pub describe_to: unsafe fn(*const IsControl3Matcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsControl3Matcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsControl3Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_CONTROL3_MATCHER_VTABLE: rt::Const<(rt::VTable<IsControl3MatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsControl3MatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBeginRegionMatcher {
    pub base: TestNodeMatcher,
    pub effect_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsBeginRegionMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsBeginRegionMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.effect_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(effect_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::BeginRegion),
            effect_matcher: <Matcher<Ptr<Node>>>::new_copy(effect_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_BEGIN_REGION_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                Ptr::to(&mut rt::scoped(string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>))).0),
                self.effect_matcher.p(),
                listener,
            )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBeginRegionMatcherVtable {
    pub destroy: unsafe fn(*mut IsBeginRegionMatcher),
    pub delete: unsafe fn(*mut IsBeginRegionMatcher),
    pub describe_to: unsafe fn(*const IsBeginRegionMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsBeginRegionMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsBeginRegionMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_BEGIN_REGION_MATCHER_VTABLE: rt::Const<(rt::VTable<IsBeginRegionMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsBeginRegionMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFinishRegionMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsFinishRegionMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsFinishRegionMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.effect_matcher.destroy();
        self.value_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(value_matcher: Ptr<Matcher<Ptr<Node>>>, effect_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::FinishRegion),
            value_matcher: <Matcher<Ptr<Node>>>::new_copy(value_matcher),
            effect_matcher: <Matcher<Ptr<Node>>>::new_copy(effect_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_FINISH_REGION_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c") and effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                    {
                        *t_2.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.effect_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFinishRegionMatcherVtable {
    pub destroy: unsafe fn(*mut IsFinishRegionMatcher),
    pub delete: unsafe fn(*mut IsFinishRegionMatcher),
    pub describe_to: unsafe fn(*const IsFinishRegionMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsFinishRegionMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsFinishRegionMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_FINISH_REGION_MATCHER_VTABLE: rt::Const<(rt::VTable<IsFinishRegionMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsFinishRegionMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsReturnMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub value2_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
    pub has_second_return_value: bool,
}

#[cfg(feature = "unittests")]
rt::derives!(IsReturnMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsReturnMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.value2_matcher.destroy();
        self.value_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        value_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::Return);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_RETURN_MATCHER_VTABLE));
        self.m().value_matcher = <Matcher<Ptr<Node>>>::new_copy(value_matcher);
        self.value2_matcher.construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
        self.m().has_second_return_value = false;
    }

    #[inline]
    pub unsafe fn new(
        value_matcher: Ptr<Matcher<Ptr<Node>>>,
        value2_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Return),
            value_matcher: <Matcher<Ptr<Node>>>::new_copy(value_matcher),
            value2_matcher: <Matcher<Ptr<Node>>>::new_copy(value2_matcher),
            effect_matcher: <Matcher<Ptr<Node>>>::new_copy(effect_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
            has_second_return_value: true,
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_RETURN_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose value (".p());
        self.value_matcher.describe_to(os);
        if self.has_second_return_value {
            print_str(os, c") and second value (".p());
            self.value2_matcher.describe_to(os);
        }
        print_str(os, c") and effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && (!self.has_second_return_value
                || print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                    {
                        *t_2.p().m() = string::with_value(c"value2".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.value2_matcher.p(),
                    listener,
                ))
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t_3.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_4, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_4.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsReturnMatcherVtable {
    pub destroy: unsafe fn(*mut IsReturnMatcher),
    pub delete: unsafe fn(*mut IsReturnMatcher),
    pub describe_to: unsafe fn(*const IsReturnMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsReturnMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsReturnMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_RETURN_MATCHER_VTABLE: rt::Const<(rt::VTable<IsReturnMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsReturnMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTerminateMatcher {
    pub base: TestNodeMatcher,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsTerminateMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsTerminateMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(effect_matcher: Ptr<Matcher<Ptr<Node>>>, control_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Terminate),
            effect_matcher: <Matcher<Ptr<Node>>>::new_copy(effect_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_TERMINATE_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_2.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTerminateMatcherVtable {
    pub destroy: unsafe fn(*mut IsTerminateMatcher),
    pub delete: unsafe fn(*mut IsTerminateMatcher),
    pub describe_to: unsafe fn(*const IsTerminateMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsTerminateMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsTerminateMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_TERMINATE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsTerminateMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsTerminateMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTypeGuardMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsTypeGuardMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsTypeGuardMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.value_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(value_matcher: Ptr<Matcher<Ptr<Node>>>, control_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::TypeGuard),
            value_matcher: <Matcher<Ptr<Node>>>::new_copy(value_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_TYPE_GUARD_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_2.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTypeGuardMatcherVtable {
    pub destroy: unsafe fn(*mut IsTypeGuardMatcher),
    pub delete: unsafe fn(*mut IsTypeGuardMatcher),
    pub describe_to: unsafe fn(*const IsTypeGuardMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsTypeGuardMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsTypeGuardMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_TYPE_GUARD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsTypeGuardMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsTypeGuardMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsConstantMatcher<T> {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<T>,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
rt::derives!([T: Copy] IsConstantMatcher<T>, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl<T: Copy> IsConstantMatcher<T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MatcherBase<T>: Destroy,
    {
        self.value_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain<U: Copy, V: Copy>(
        &self,
        node: Ptr<Node>,
        listener: Ptr<MatchResultListener>,
    ) -> bool
    where
        MatchResultListener: Shl<T>,
    {
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                op_parameter::<T, U, V>(node.op()),
                Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0),
                self.value_matcher.p(),
                listener,
            )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsConstantMatcherVtable<T> {
    pub destroy: unsafe fn(*mut IsConstantMatcher<T>),
    pub delete: unsafe fn(*mut IsConstantMatcher<T>),
    pub describe_to: unsafe fn(*const IsConstantMatcher<T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsConstantMatcher<T>, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsConstantMatcher<T>, *mut Node, *mut MatchResultListener) -> bool,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFloat64ConstantMatcher {
    pub base: TestNodeMatcher,
    pub value_matcher: Matcher<f64>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsFloat64ConstantMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsFloat64ConstantMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.value_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, value_matcher: Ptr<Matcher<f64>>) -> Self {
        let mut this =
            Self { base: TestNodeMatcher::new(opcode), value_matcher: <Matcher<f64>>::new_copy(value_matcher) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_FLOAT64_CONSTANT_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut op_parameter::<Float64, OpEqualTo<Float64>, OpHash<Float64>>(node.op()).get_scalar()),
                Ptr::to(&mut rt::scoped(string::with_value(c"value".p(), rt::zeroed!(allocator<i8>))).0),
                self.value_matcher.p(),
                listener,
            )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsFloat64ConstantMatcherVtable {
    pub destroy: unsafe fn(*mut IsFloat64ConstantMatcher),
    pub delete: unsafe fn(*mut IsFloat64ConstantMatcher),
    pub describe_to: unsafe fn(*const IsFloat64ConstantMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsFloat64ConstantMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsFloat64ConstantMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_FLOAT64_CONSTANT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsFloat64ConstantMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsFloat64ConstantMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSelectMatcher {
    pub base: TestNodeMatcher,
    pub type_matcher: Matcher<MachineRepresentation>,
    pub value0_matcher: Matcher<Ptr<Node>>,
    pub value1_matcher: Matcher<Ptr<Node>>,
    pub value2_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsSelectMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsSelectMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.value2_matcher.destroy();
        self.value1_matcher.destroy();
        self.value0_matcher.destroy();
        self.type_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        type_matcher: Ptr<Matcher<MachineRepresentation>>,
        value0_matcher: Ptr<Matcher<Ptr<Node>>>,
        value1_matcher: Ptr<Matcher<Ptr<Node>>>,
        value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Select),
            type_matcher: <Matcher<MachineRepresentation>>::new_copy(type_matcher),
            value0_matcher: <Matcher<Ptr<Node>>>::new_copy(value0_matcher),
            value1_matcher: <Matcher<Ptr<Node>>>::new_copy(value1_matcher),
            value2_matcher: <Matcher<Ptr<Node>>>::new_copy(value2_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_SELECT_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose representation (".p());
        self.type_matcher.describe_to(os);
        print_str(os, c"), value0 (".p());
        self.value0_matcher.describe_to(os);
        print_str(os, c"), value1 (".p());
        self.value1_matcher.describe_to(os);
        print_str(os, c") and value2 (".p());
        self.value2_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut select_parameters_of(node.op()).representation()),
                {
                    *t.p().m() = string::with_value(c"representation".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.type_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"value0".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.value0_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"value1".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.value1_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_4, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                    {
                        *t_4.p().m() = string::with_value(c"value2".p(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    self.value2_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSelectMatcherVtable {
    pub destroy: unsafe fn(*mut IsSelectMatcher),
    pub delete: unsafe fn(*mut IsSelectMatcher),
    pub describe_to: unsafe fn(*const IsSelectMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsSelectMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsSelectMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_SELECT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsSelectMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsSelectMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhiMatcher {
    pub base: TestNodeMatcher,
    pub type_matcher: Matcher<MachineRepresentation>,
    pub value0_matcher: Matcher<Ptr<Node>>,
    pub value1_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsPhiMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsPhiMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.value1_matcher.destroy();
        self.value0_matcher.destroy();
        self.type_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        type_matcher: Ptr<Matcher<MachineRepresentation>>,
        value0_matcher: Ptr<Matcher<Ptr<Node>>>,
        value1_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Phi),
            type_matcher: <Matcher<MachineRepresentation>>::new_copy(type_matcher),
            value0_matcher: <Matcher<Ptr<Node>>>::new_copy(value0_matcher),
            value1_matcher: <Matcher<Ptr<Node>>>::new_copy(value1_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_PHI_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose representation (".p());
        self.type_matcher.describe_to(os);
        print_str(os, c"), value0 (".p());
        self.value0_matcher.describe_to(os);
        print_str(os, c"), value1 (".p());
        self.value1_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut phi_representation_of(node.op())),
                {
                    *t.p().m() = string::with_value(c"representation".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.type_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"value0".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.value0_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"value1".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.value1_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_4, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_4.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhiMatcherVtable {
    pub destroy: unsafe fn(*mut IsPhiMatcher),
    pub delete: unsafe fn(*mut IsPhiMatcher),
    pub describe_to: unsafe fn(*const IsPhiMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsPhiMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsPhiMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_PHI_MATCHER_VTABLE: rt::Const<(rt::VTable<IsPhiMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsPhiMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhi2Matcher {
    pub base: TestNodeMatcher,
    pub type_matcher: Matcher<MachineRepresentation>,
    pub value0_matcher: Matcher<Ptr<Node>>,
    pub value1_matcher: Matcher<Ptr<Node>>,
    pub value2_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsPhi2Matcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsPhi2Matcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.value2_matcher.destroy();
        self.value1_matcher.destroy();
        self.value0_matcher.destroy();
        self.type_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        type_matcher: Ptr<Matcher<MachineRepresentation>>,
        value0_matcher: Ptr<Matcher<Ptr<Node>>>,
        value1_matcher: Ptr<Matcher<Ptr<Node>>>,
        value2_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::Phi);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_PHI2_MATCHER_VTABLE));
        self.m().type_matcher = <Matcher<MachineRepresentation>>::new_copy(type_matcher);
        self.m().value0_matcher = <Matcher<Ptr<Node>>>::new_copy(value0_matcher);
        self.m().value1_matcher = <Matcher<Ptr<Node>>>::new_copy(value1_matcher);
        self.m().value2_matcher = <Matcher<Ptr<Node>>>::new_copy(value2_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose representation (".p());
        self.type_matcher.describe_to(os);
        print_str(os, c"), value0 (".p());
        self.value0_matcher.describe_to(os);
        print_str(os, c"), value1 (".p());
        self.value1_matcher.describe_to(os);
        print_str(os, c"), value2 (".p());
        self.value2_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut phi_representation_of(node.op())),
                {
                    *t.p().m() = string::with_value(c"representation".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.type_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"value0".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.value0_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"value1".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.value1_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                {
                    *t_4.p().m() = string::with_value(c"value2".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.value2_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_5, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_5.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsPhi2MatcherVtable {
    pub destroy: unsafe fn(*mut IsPhi2Matcher),
    pub delete: unsafe fn(*mut IsPhi2Matcher),
    pub describe_to: unsafe fn(*const IsPhi2Matcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsPhi2Matcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsPhi2Matcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_PHI2_MATCHER_VTABLE: rt::Const<(rt::VTable<IsPhi2MatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsPhi2MatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsEffectPhiMatcher {
    pub base: TestNodeMatcher,
    pub effect0_matcher: Matcher<Ptr<Node>>,
    pub effect1_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsEffectPhiMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsEffectPhiMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect1_matcher.destroy();
        self.effect0_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        effect0_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect1_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::EffectPhi),
            effect0_matcher: <Matcher<Ptr<Node>>>::new_copy(effect0_matcher),
            effect1_matcher: <Matcher<Ptr<Node>>>::new_copy(effect1_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_EFFECT_PHI_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c"), effect0 (".p());
        self.effect0_matcher.describe_to(os);
        print_str(os, c"), effect1 (".p());
        self.effect1_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"effect0".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.effect0_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 1)),
                {
                    *t_2.p().m() = string::with_value(c"effect1".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.effect1_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_3, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_3.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsEffectPhiMatcherVtable {
    pub destroy: unsafe fn(*mut IsEffectPhiMatcher),
    pub delete: unsafe fn(*mut IsEffectPhiMatcher),
    pub describe_to: unsafe fn(*const IsEffectPhiMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsEffectPhiMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsEffectPhiMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_EFFECT_PHI_MATCHER_VTABLE: rt::Const<(rt::VTable<IsEffectPhiMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsEffectPhiMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsProjectionMatcher {
    pub base: TestNodeMatcher,
    pub index_matcher: Matcher<usize>,
    pub base_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsProjectionMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsProjectionMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.base_matcher.destroy();
        self.index_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(index_matcher: Ptr<Matcher<usize>>, base_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Projection),
            index_matcher: <Matcher<usize>>::new_copy(index_matcher),
            base_matcher: <Matcher<Ptr<Node>>>::new_copy(base_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_PROJECTION_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c") and base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                op_parameter::<usize, OpEqualTo<usize>, OpHash<usize>>(node.op()),
                {
                    *t.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.index_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                    {
                        *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.base_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsProjectionMatcherVtable {
    pub destroy: unsafe fn(*mut IsProjectionMatcher),
    pub delete: unsafe fn(*mut IsProjectionMatcher),
    pub describe_to: unsafe fn(*const IsProjectionMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsProjectionMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsProjectionMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_PROJECTION_MATCHER_VTABLE: rt::Const<(rt::VTable<IsProjectionMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsProjectionMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCallMatcher {
    pub base: TestNodeMatcher,
    pub descriptor_matcher: Matcher<Ptr<CallDescriptor>>,
    pub value_matchers: VectorNodeMatcher,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsCallMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsCallMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.value_matchers.destroy_2();
        self.descriptor_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
        value_matchers: Ptr<VectorNodeMatcher>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Call),
            descriptor_matcher: <Matcher<Ptr<CallDescriptor>>>::new_copy(descriptor_matcher),
            value_matchers: VectorNodeMatcher::new_copy_vector(value_matchers),
            effect_matcher: <Matcher<Ptr<Node>>>::new_copy(effect_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_CALL_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        for i in 0..self.value_matchers.size() {
            if i == 0 {
                print_str(os, c" whose value0 (".p());
            } else {
                print_str(print_str(os, c"), value".p()).shl_usize(i), c" (".p());
            }
            self.value_matchers.index(i).describe_to(os);
        }
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        if !TestNodeMatcher::match_and_explain(self, node, listener)
            || !print_match_and_explain(
                Ptr::to(&mut call_descriptor_of(node.op())),
                Ptr::to(&mut rt::scoped(string::with_value(c"descriptor".p(), rt::zeroed!(allocator<i8>))).0),
                self.descriptor_matcher.p(),
                listener,
            )
        {
            return false;
        }
        for i in 0..self.value_matchers.size() {
            rt::object!(ost = ostringstream::construct());
            print_str(ost.cast(), c"value".p()).shl_usize(i);
            if {
                rt::temp!(t, string);
                !print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, i as i32)),
                    {
                        ost.str(t.p());
                        t.live()
                    },
                    self.value_matchers.index(i),
                    listener,
                )
            } {
                return false;
            }
        }
        let mut effect_node: Ptr<Node> = Ptr::null();
        let mut control_node: Ptr<Node> = Ptr::null();
        if NodeProperties::first_effect_index(node) < node.input_count() {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < node.input_count() {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        rt::scoped!(string, t = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>)));
        print_match_and_explain(effect_node.p(), t.p(), self.effect_matcher.p(), listener) && {
            rt::scoped!(string, t_2 = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>)));
            print_match_and_explain(control_node.p(), t_2.p(), self.control_matcher.p(), listener)
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsCallMatcherVtable {
    pub destroy: unsafe fn(*mut IsCallMatcher),
    pub delete: unsafe fn(*mut IsCallMatcher),
    pub describe_to: unsafe fn(*const IsCallMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsCallMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsCallMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_CALL_MATCHER_VTABLE: rt::Const<(rt::VTable<IsCallMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsCallMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTailCallMatcher {
    pub base: TestNodeMatcher,
    pub descriptor_matcher: Matcher<Ptr<CallDescriptor>>,
    pub value_matchers: VectorNodeMatcher,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsTailCallMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsTailCallMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.value_matchers.destroy_2();
        self.descriptor_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
        value_matchers: Ptr<VectorNodeMatcher>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::TailCall),
            descriptor_matcher: <Matcher<Ptr<CallDescriptor>>>::new_copy(descriptor_matcher),
            value_matchers: VectorNodeMatcher::new_copy_vector(value_matchers),
            effect_matcher: <Matcher<Ptr<Node>>>::new_copy(effect_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_TAIL_CALL_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        for i in 0..self.value_matchers.size() {
            if i == 0 {
                print_str(os, c" whose value0 (".p());
            } else {
                print_str(print_str(os, c"), value".p()).shl_usize(i), c" (".p());
            }
            self.value_matchers.index(i).describe_to(os);
        }
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        if !TestNodeMatcher::match_and_explain(self, node, listener)
            || !print_match_and_explain(
                Ptr::to(&mut call_descriptor_of(node.op())),
                Ptr::to(&mut rt::scoped(string::with_value(c"descriptor".p(), rt::zeroed!(allocator<i8>))).0),
                self.descriptor_matcher.p(),
                listener,
            )
        {
            return false;
        }
        for i in 0..self.value_matchers.size() {
            rt::object!(ost = ostringstream::construct());
            print_str(ost.cast(), c"value".p()).shl_usize(i);
            if {
                rt::temp!(t, string);
                !print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, i as i32)),
                    {
                        ost.str(t.p());
                        t.live()
                    },
                    self.value_matchers.index(i),
                    listener,
                )
            } {
                return false;
            }
        }
        let mut effect_node: Ptr<Node> = Ptr::null();
        let mut control_node: Ptr<Node> = Ptr::null();
        if NodeProperties::first_effect_index(node) < node.input_count() {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < node.input_count() {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        rt::scoped!(string, t = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>)));
        print_match_and_explain(effect_node.p(), t.p(), self.effect_matcher.p(), listener) && {
            rt::scoped!(string, t_2 = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>)));
            print_match_and_explain(control_node.p(), t_2.p(), self.control_matcher.p(), listener)
        }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTailCallMatcherVtable {
    pub destroy: unsafe fn(*mut IsTailCallMatcher),
    pub delete: unsafe fn(*mut IsTailCallMatcher),
    pub describe_to: unsafe fn(*const IsTailCallMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsTailCallMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsTailCallMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_TAIL_CALL_MATCHER_VTABLE: rt::Const<(rt::VTable<IsTailCallMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsTailCallMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSpeculativeBinopMatcher {
    pub base: TestNodeMatcher,
    pub hint_matcher: Matcher<NumberOperationHint>,
    pub lhs_matcher: Matcher<Ptr<Node>>,
    pub rhs_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsSpeculativeBinopMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsSpeculativeBinopMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.rhs_matcher.destroy();
        self.lhs_matcher.destroy();
        self.hint_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        opcode: IrOpcodeValue,
        hint_matcher: Ptr<Matcher<NumberOperationHint>>,
        lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
        rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(opcode);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_SPECULATIVE_BINOP_MATCHER_VTABLE));
        self.m().hint_matcher = <Matcher<NumberOperationHint>>::new_copy(hint_matcher);
        self.m().lhs_matcher = <Matcher<Ptr<Node>>>::new_copy(lhs_matcher);
        self.m().rhs_matcher = <Matcher<Ptr<Node>>>::new_copy(rhs_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut number_operation_hint_of(node.op())),
                {
                    *t.p().m() = string::with_value(c"hints".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.hint_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"lhs".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.lhs_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"rhs".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.rhs_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t_4.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_5, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_5.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsSpeculativeBinopMatcherVtable {
    pub destroy: unsafe fn(*mut IsSpeculativeBinopMatcher),
    pub delete: unsafe fn(*mut IsSpeculativeBinopMatcher),
    pub describe_to: unsafe fn(*const IsSpeculativeBinopMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsSpeculativeBinopMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsSpeculativeBinopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_SPECULATIVE_BINOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsSpeculativeBinopMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsSpeculativeBinopMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut TestNodeMatcher).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAllocateMatcher {
    pub base: TestNodeMatcher,
    pub size_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsAllocateMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsAllocateMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.size_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        size_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Allocate),
            size_matcher: <Matcher<Ptr<Node>>>::new_copy(size_matcher),
            effect_matcher: <Matcher<Ptr<Node>>>::new_copy(effect_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_ALLOCATE_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"size".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.size_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_3, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_3.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsAllocateMatcherVtable {
    pub destroy: unsafe fn(*mut IsAllocateMatcher),
    pub delete: unsafe fn(*mut IsAllocateMatcher),
    pub describe_to: unsafe fn(*const IsAllocateMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsAllocateMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsAllocateMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_ALLOCATE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsAllocateMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsAllocateMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { Ptr::new(p0 as *mut TestNodeMatcher).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFieldMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<FieldAccess>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsLoadFieldMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsLoadFieldMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.base_matcher.destroy();
        self.access_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        access_matcher: Ptr<Matcher<FieldAccess>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::LoadField),
            access_matcher: <Matcher<FieldAccess>>::new_copy(access_matcher),
            base_matcher: <Matcher<Ptr<Node>>>::new_copy(base_matcher),
            effect_matcher: <Matcher<Ptr<Node>>>::new_copy(effect_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_LOAD_FIELD_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose access (".p());
        self.access_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                field_access_of(node.op()),
                {
                    *t.p().m() = string::with_value(c"access".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.access_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t_3.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_4, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_4.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFieldMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadFieldMatcher),
    pub delete: unsafe fn(*mut IsLoadFieldMatcher),
    pub describe_to: unsafe fn(*const IsLoadFieldMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadFieldMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsLoadFieldMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_LOAD_FIELD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadFieldMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsLoadFieldMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreFieldMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<FieldAccess>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsStoreFieldMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsStoreFieldMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.value_matcher.destroy();
        self.base_matcher.destroy();
        self.access_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        access_matcher: Ptr<Matcher<FieldAccess>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        value_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::StoreField);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_STORE_FIELD_MATCHER_VTABLE));
        self.m().access_matcher = <Matcher<FieldAccess>>::new_copy(access_matcher);
        self.m().base_matcher = <Matcher<Ptr<Node>>>::new_copy(base_matcher);
        self.m().value_matcher = <Matcher<Ptr<Node>>>::new_copy(value_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose access (".p());
        self.access_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                field_access_of(node.op()),
                {
                    *t.p().m() = string::with_value(c"access".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.access_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t_4.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_5, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_5.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreFieldMatcherVtable {
    pub destroy: unsafe fn(*mut IsStoreFieldMatcher),
    pub delete: unsafe fn(*mut IsStoreFieldMatcher),
    pub describe_to: unsafe fn(*const IsStoreFieldMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsStoreFieldMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsStoreFieldMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_STORE_FIELD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStoreFieldMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsStoreFieldMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadElementMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<ElementAccess>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub index_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsLoadElementMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsLoadElementMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.index_matcher.destroy();
        self.base_matcher.destroy();
        self.access_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        access_matcher: Ptr<Matcher<ElementAccess>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::LoadElement);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_LOAD_ELEMENT_MATCHER_VTABLE));
        self.m().access_matcher = <Matcher<ElementAccess>>::new_copy(access_matcher);
        self.m().base_matcher = <Matcher<Ptr<Node>>>::new_copy(base_matcher);
        self.m().index_matcher = <Matcher<Ptr<Node>>>::new_copy(index_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose access (".p());
        self.access_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                element_access_of(node.op()),
                {
                    *t.p().m() = string::with_value(c"access".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.access_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.index_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t_4.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_5, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_5.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_5.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadElementMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadElementMatcher),
    pub delete: unsafe fn(*mut IsLoadElementMatcher),
    pub describe_to: unsafe fn(*const IsLoadElementMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadElementMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsLoadElementMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_LOAD_ELEMENT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadElementMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsLoadElementMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreElementMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<ElementAccess>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub index_matcher: Matcher<Ptr<Node>>,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsStoreElementMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsStoreElementMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.value_matcher.destroy();
        self.index_matcher.destroy();
        self.base_matcher.destroy();
        self.access_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        access_matcher: Ptr<Matcher<ElementAccess>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
        value_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::StoreElement);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_STORE_ELEMENT_MATCHER_VTABLE));
        self.m().access_matcher = <Matcher<ElementAccess>>::new_copy(access_matcher);
        self.m().base_matcher = <Matcher<Ptr<Node>>>::new_copy(base_matcher);
        self.m().index_matcher = <Matcher<Ptr<Node>>>::new_copy(index_matcher);
        self.m().value_matcher = <Matcher<Ptr<Node>>>::new_copy(value_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose access (".p());
        self.access_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c"), value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                element_access_of(node.op()),
                {
                    *t.p().m() = string::with_value(c"access".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.access_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.index_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                {
                    *t_4.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t_5.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_6, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_6.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_6.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreElementMatcherVtable {
    pub destroy: unsafe fn(*mut IsStoreElementMatcher),
    pub delete: unsafe fn(*mut IsStoreElementMatcher),
    pub describe_to: unsafe fn(*const IsStoreElementMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsStoreElementMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsStoreElementMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_STORE_ELEMENT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStoreElementMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsStoreElementMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineType>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub index_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsLoadMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsLoadMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.index_matcher.destroy();
        self.base_matcher.destroy();
        self.rep_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose rep (".p());
        self.rep_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        rep_matcher: Ptr<Matcher<MachineType>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::Load);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_LOAD_MATCHER_VTABLE));
        self.m().rep_matcher = <Matcher<MachineType>>::new_copy(rep_matcher);
        self.m().base_matcher = <Matcher<Ptr<Node>>>::new_copy(base_matcher);
        self.m().index_matcher = <Matcher<Ptr<Node>>>::new_copy(index_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        let mut effect_node: Ptr<Node> = Ptr::null();
        let mut control_node: Ptr<Node> = Ptr::null();
        if NodeProperties::first_effect_index(node) < node.input_count() {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < node.input_count() {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        let rep: MachineType = if matches!(node.opcode(), IrOpcodeValue::LoadFromObject) {
            object_access_of(node.op()).machine_type
        } else {
            load_representation_of(node.op())
        };
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                rep.p(),
                {
                    *t.p().m() = string::with_value(c"rep".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.rep_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.index_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                effect_node.p(),
                {
                    *t_4.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::scoped!(string, t_5 = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>)));
                print_match_and_explain(control_node.p(), t_5.p(), self.control_matcher.p(), listener)
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadMatcher),
    pub delete: unsafe fn(*mut IsLoadMatcher),
    pub describe_to: unsafe fn(*const IsLoadMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsLoadMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_LOAD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsLoadMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedLoadMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineType>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub index_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsUnalignedLoadMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsUnalignedLoadMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.index_matcher.destroy();
        self.base_matcher.destroy();
        self.rep_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose rep (".p());
        self.rep_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        rep_matcher: Ptr<Matcher<MachineType>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::UnalignedLoad);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_UNALIGNED_LOAD_MATCHER_VTABLE));
        self.m().rep_matcher = <Matcher<MachineType>>::new_copy(rep_matcher);
        self.m().base_matcher = <Matcher<Ptr<Node>>>::new_copy(base_matcher);
        self.m().index_matcher = <Matcher<Ptr<Node>>>::new_copy(index_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        let mut effect_node: Ptr<Node> = Ptr::null();
        let mut control_node: Ptr<Node> = Ptr::null();
        if NodeProperties::first_effect_index(node) < node.input_count() {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < node.input_count() {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        let rep: MachineType = if matches!(node.opcode(), IrOpcodeValue::LoadFromObject) {
            object_access_of(node.op()).machine_type
        } else {
            load_representation_of(node.op())
        };
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                rep.p(),
                {
                    *t.p().m() = string::with_value(c"rep".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.rep_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.index_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                effect_node.p(),
                {
                    *t_4.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::scoped!(string, t_5 = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>)));
                print_match_and_explain(control_node.p(), t_5.p(), self.control_matcher.p(), listener)
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedLoadMatcherVtable {
    pub destroy: unsafe fn(*mut IsUnalignedLoadMatcher),
    pub delete: unsafe fn(*mut IsUnalignedLoadMatcher),
    pub describe_to: unsafe fn(*const IsUnalignedLoadMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsUnalignedLoadMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsUnalignedLoadMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_UNALIGNED_LOAD_MATCHER_VTABLE: rt::Const<(rt::VTable<IsUnalignedLoadMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsUnalignedLoadMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFromObjectMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineType>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub index_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsLoadFromObjectMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsLoadFromObjectMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.index_matcher.destroy();
        self.base_matcher.destroy();
        self.rep_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose rep (".p());
        self.rep_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        rep_matcher: Ptr<Matcher<MachineType>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::LoadFromObject);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_LOAD_FROM_OBJECT_MATCHER_VTABLE));
        self.m().rep_matcher = <Matcher<MachineType>>::new_copy(rep_matcher);
        self.m().base_matcher = <Matcher<Ptr<Node>>>::new_copy(base_matcher);
        self.m().index_matcher = <Matcher<Ptr<Node>>>::new_copy(index_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        let mut effect_node: Ptr<Node> = Ptr::null();
        let mut control_node: Ptr<Node> = Ptr::null();
        if NodeProperties::first_effect_index(node) < node.input_count() {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < node.input_count() {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        let rep: MachineType = if matches!(node.opcode(), IrOpcodeValue::LoadFromObject) {
            object_access_of(node.op()).machine_type
        } else {
            load_representation_of(node.op())
        };
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                rep.p(),
                {
                    *t.p().m() = string::with_value(c"rep".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.rep_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.index_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                effect_node.p(),
                {
                    *t_4.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::scoped!(string, t_5 = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>)));
                print_match_and_explain(control_node.p(), t_5.p(), self.control_matcher.p(), listener)
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadFromObjectMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadFromObjectMatcher),
    pub delete: unsafe fn(*mut IsLoadFromObjectMatcher),
    pub describe_to: unsafe fn(*const IsLoadFromObjectMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadFromObjectMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsLoadFromObjectMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_LOAD_FROM_OBJECT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadFromObjectMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsLoadFromObjectMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadImmutableMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineType>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub index_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsLoadImmutableMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsLoadImmutableMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.index_matcher.destroy();
        self.base_matcher.destroy();
        self.rep_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        rep_matcher: Ptr<Matcher<MachineType>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::LoadImmutable),
            rep_matcher: <Matcher<MachineType>>::new_copy(rep_matcher),
            base_matcher: <Matcher<Ptr<Node>>>::new_copy(base_matcher),
            index_matcher: <Matcher<Ptr<Node>>>::new_copy(index_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_LOAD_IMMUTABLE_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose rep (".p());
        self.rep_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c") and index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        let rep = load_representation_of(node.op());
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                rep.p(),
                {
                    *t.p().m() = string::with_value(c"rep".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.rep_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_3, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                    {
                        *t_3.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    self.index_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadImmutableMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadImmutableMatcher),
    pub delete: unsafe fn(*mut IsLoadImmutableMatcher),
    pub describe_to: unsafe fn(*const IsLoadImmutableMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadImmutableMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsLoadImmutableMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_LOAD_IMMUTABLE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadImmutableMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsLoadImmutableMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<StoreRepresentation>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub index_matcher: Matcher<Ptr<Node>>,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsStoreMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsStoreMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.value_matcher.destroy();
        self.index_matcher.destroy();
        self.base_matcher.destroy();
        self.rep_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose rep (".p());
        self.rep_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c"), value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        rep_matcher: Ptr<Matcher<StoreRepresentation>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
        value_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::Store);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_STORE_MATCHER_VTABLE));
        self.m().rep_matcher = <Matcher<StoreRepresentation>>::new_copy(rep_matcher);
        self.m().base_matcher = <Matcher<Ptr<Node>>>::new_copy(base_matcher);
        self.m().index_matcher = <Matcher<Ptr<Node>>>::new_copy(index_matcher);
        self.m().value_matcher = <Matcher<Ptr<Node>>>::new_copy(value_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        let mut effect_node: Ptr<Node> = Ptr::null();
        let mut control_node: Ptr<Node> = Ptr::null();
        if NodeProperties::first_effect_index(node) < node.input_count() {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < node.input_count() {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                op_parameter::<StoreRepresentation, OpEqualTo<StoreRepresentation>, OpHash<StoreRepresentation>>(
                    node.op(),
                ),
                {
                    *t.p().m() = string::with_value(c"rep".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.rep_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.index_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                {
                    *t_4.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                effect_node.p(),
                {
                    *t_5.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::scoped!(string, t_6 = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>)));
                print_match_and_explain(control_node.p(), t_6.p(), self.control_matcher.p(), listener)
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreMatcherVtable {
    pub destroy: unsafe fn(*mut IsStoreMatcher),
    pub delete: unsafe fn(*mut IsStoreMatcher),
    pub describe_to: unsafe fn(*const IsStoreMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsStoreMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsStoreMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_STORE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStoreMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsStoreMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedStoreMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<MachineRepresentation>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub index_matcher: Matcher<Ptr<Node>>,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsUnalignedStoreMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsUnalignedStoreMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.value_matcher.destroy();
        self.index_matcher.destroy();
        self.base_matcher.destroy();
        self.rep_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose rep (".p());
        self.rep_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c"), value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        rep_matcher: Ptr<Matcher<MachineRepresentation>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
        value_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::UnalignedStore);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_UNALIGNED_STORE_MATCHER_VTABLE));
        self.m().rep_matcher = <Matcher<MachineRepresentation>>::new_copy(rep_matcher);
        self.m().base_matcher = <Matcher<Ptr<Node>>>::new_copy(base_matcher);
        self.m().index_matcher = <Matcher<Ptr<Node>>>::new_copy(index_matcher);
        self.m().value_matcher = <Matcher<Ptr<Node>>>::new_copy(value_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        let mut effect_node: Ptr<Node> = Ptr::null();
        let mut control_node: Ptr<Node> = Ptr::null();
        if NodeProperties::first_effect_index(node) < node.input_count() {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < node.input_count() {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                op_parameter::<MachineRepresentation, OpEqualTo<MachineRepresentation>, OpHash<MachineRepresentation>>(
                    node.op(),
                ),
                {
                    *t.p().m() = string::with_value(c"rep".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.rep_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.index_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                {
                    *t_4.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                effect_node.p(),
                {
                    *t_5.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::scoped!(string, t_6 = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>)));
                print_match_and_explain(control_node.p(), t_6.p(), self.control_matcher.p(), listener)
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnalignedStoreMatcherVtable {
    pub destroy: unsafe fn(*mut IsUnalignedStoreMatcher),
    pub delete: unsafe fn(*mut IsUnalignedStoreMatcher),
    pub describe_to: unsafe fn(*const IsUnalignedStoreMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsUnalignedStoreMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsUnalignedStoreMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_UNALIGNED_STORE_MATCHER_VTABLE: rt::Const<(rt::VTable<IsUnalignedStoreMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsUnalignedStoreMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreToObjectMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<ObjectAccess>,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub index_matcher: Matcher<Ptr<Node>>,
    pub value_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsStoreToObjectMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsStoreToObjectMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.value_matcher.destroy();
        self.index_matcher.destroy();
        self.base_matcher.destroy();
        self.rep_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose rep (".p());
        self.rep_matcher.describe_to(os);
        print_str(os, c"), base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), index (".p());
        self.index_matcher.describe_to(os);
        print_str(os, c"), value (".p());
        self.value_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn construct(
        &self,
        rep_matcher: Ptr<Matcher<ObjectAccess>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
        value_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        *self.p().cast::<TestNodeMatcher>().m() = TestNodeMatcher::new(IrOpcodeValue::StoreToObject);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_STORE_TO_OBJECT_MATCHER_VTABLE));
        self.m().rep_matcher = <Matcher<ObjectAccess>>::new_copy(rep_matcher);
        self.m().base_matcher = <Matcher<Ptr<Node>>>::new_copy(base_matcher);
        self.m().index_matcher = <Matcher<Ptr<Node>>>::new_copy(index_matcher);
        self.m().value_matcher = <Matcher<Ptr<Node>>>::new_copy(value_matcher);
        self.m().effect_matcher = <Matcher<Ptr<Node>>>::new_copy(effect_matcher);
        self.m().control_matcher = <Matcher<Ptr<Node>>>::new_copy(control_matcher);
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        let mut effect_node: Ptr<Node> = Ptr::null();
        let mut control_node: Ptr<Node> = Ptr::null();
        if NodeProperties::first_effect_index(node) < node.input_count() {
            effect_node = NodeProperties::get_effect_input(node, 0);
        }
        if NodeProperties::first_control_index(node) < node.input_count() {
            control_node = NodeProperties::get_control_input(node, 0);
        }
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        rt::temp!(t_4, string);
        rt::temp!(t_5, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                op_parameter::<ObjectAccess, OpEqualTo<ObjectAccess>, OpHash<ObjectAccess>>(node.op()),
                {
                    *t.p().m() = string::with_value(c"rep".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.rep_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t_2.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_3.p().m() = string::with_value(c"index".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.index_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                {
                    *t_4.p().m() = string::with_value(c"value".p(), rt::zeroed!(allocator<i8>));
                    t_4.live()
                },
                self.value_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                effect_node.p(),
                {
                    *t_5.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_5.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::scoped!(string, t_6 = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>)));
                print_match_and_explain(control_node.p(), t_6.p(), self.control_matcher.p(), listener)
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStoreToObjectMatcherVtable {
    pub destroy: unsafe fn(*mut IsStoreToObjectMatcher),
    pub delete: unsafe fn(*mut IsStoreToObjectMatcher),
    pub describe_to: unsafe fn(*const IsStoreToObjectMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsStoreToObjectMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsStoreToObjectMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_STORE_TO_OBJECT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStoreToObjectMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsStoreToObjectMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStackSlotMatcher {
    pub base: TestNodeMatcher,
    pub rep_matcher: Matcher<StackSlotRepresentation>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsStackSlotMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsStackSlotMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.rep_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(rep_matcher: Ptr<Matcher<StackSlotRepresentation>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::StackSlot),
            rep_matcher: <Matcher<StackSlotRepresentation>>::new_copy(rep_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_STACK_SLOT_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose rep (".p());
        self.rep_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                stack_slot_representation_of(node.op()),
                Ptr::to(&mut rt::scoped(string::with_value(c"rep".p(), rt::zeroed!(allocator<i8>))).0),
                self.rep_matcher.p(),
                listener,
            )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStackSlotMatcherVtable {
    pub destroy: unsafe fn(*mut IsStackSlotMatcher),
    pub delete: unsafe fn(*mut IsStackSlotMatcher),
    pub describe_to: unsafe fn(*const IsStackSlotMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsStackSlotMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsStackSlotMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_STACK_SLOT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStackSlotMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsStackSlotMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsToNumberMatcher {
    pub base: TestNodeMatcher,
    pub base_matcher: Matcher<Ptr<Node>>,
    pub context_matcher: Matcher<Ptr<Node>>,
    pub effect_matcher: Matcher<Ptr<Node>>,
    pub control_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsToNumberMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsToNumberMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.control_matcher.destroy();
        self.effect_matcher.destroy();
        self.context_matcher.destroy();
        self.base_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        context_matcher: Ptr<Matcher<Ptr<Node>>>,
        effect_matcher: Ptr<Matcher<Ptr<Node>>>,
        control_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::JSToNumber),
            base_matcher: <Matcher<Ptr<Node>>>::new_copy(base_matcher),
            context_matcher: <Matcher<Ptr<Node>>>::new_copy(context_matcher),
            effect_matcher: <Matcher<Ptr<Node>>>::new_copy(effect_matcher),
            control_matcher: <Matcher<Ptr<Node>>>::new_copy(control_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_TO_NUMBER_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose base (".p());
        self.base_matcher.describe_to(os);
        print_str(os, c"), context (".p());
        self.context_matcher.describe_to(os);
        print_str(os, c"), effect (".p());
        self.effect_matcher.describe_to(os);
        print_str(os, c") and control (".p());
        self.control_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"base".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.base_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_context_input(node)),
                {
                    *t_2.p().m() = string::with_value(c"context".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.context_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_effect_input(node, 0)),
                {
                    *t_3.p().m() = string::with_value(c"effect".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.effect_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_4, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_control_input(node, 0)),
                    {
                        *t_4.p().m() = string::with_value(c"control".p(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    self.control_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsToNumberMatcherVtable {
    pub destroy: unsafe fn(*mut IsToNumberMatcher),
    pub delete: unsafe fn(*mut IsToNumberMatcher),
    pub describe_to: unsafe fn(*const IsToNumberMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsToNumberMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsToNumberMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_TO_NUMBER_MATCHER_VTABLE: rt::Const<(rt::VTable<IsToNumberMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsToNumberMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadContextNoCellMatcher {
    pub base: TestNodeMatcher,
    pub access_matcher: Matcher<ContextAccess>,
    pub context_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsLoadContextNoCellMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsLoadContextNoCellMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.context_matcher.destroy();
        self.access_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(access_matcher: Ptr<Matcher<ContextAccess>>, context_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::JSLoadContextNoCell),
            access_matcher: <Matcher<ContextAccess>>::new_copy(access_matcher),
            context_matcher: <Matcher<Ptr<Node>>>::new_copy(context_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_LOAD_CONTEXT_NO_CELL_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose access (".p());
        self.access_matcher.describe_to(os);
        print_str(os, c") and context (".p());
        self.context_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                context_access_of(node.op()),
                {
                    *t.p().m() = string::with_value(c"access".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.access_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_context_input(node)),
                    {
                        *t_2.p().m() = string::with_value(c"context".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.context_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsLoadContextNoCellMatcherVtable {
    pub destroy: unsafe fn(*mut IsLoadContextNoCellMatcher),
    pub delete: unsafe fn(*mut IsLoadContextNoCellMatcher),
    pub describe_to: unsafe fn(*const IsLoadContextNoCellMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsLoadContextNoCellMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsLoadContextNoCellMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_LOAD_CONTEXT_NO_CELL_MATCHER_VTABLE: rt::Const<(rt::VTable<IsLoadContextNoCellMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsLoadContextNoCellMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsQuadopMatcher {
    pub base: TestNodeMatcher,
    pub a_matcher: Matcher<Ptr<Node>>,
    pub b_matcher: Matcher<Ptr<Node>>,
    pub c_matcher: Matcher<Ptr<Node>>,
    pub d_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsQuadopMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsQuadopMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.d_matcher.destroy();
        self.c_matcher.destroy();
        self.b_matcher.destroy();
        self.a_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        a_matcher: Ptr<Matcher<Ptr<Node>>>,
        b_matcher: Ptr<Matcher<Ptr<Node>>>,
        c_matcher: Ptr<Matcher<Ptr<Node>>>,
        d_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            a_matcher: <Matcher<Ptr<Node>>>::new_copy(a_matcher),
            b_matcher: <Matcher<Ptr<Node>>>::new_copy(b_matcher),
            c_matcher: <Matcher<Ptr<Node>>>::new_copy(c_matcher),
            d_matcher: <Matcher<Ptr<Node>>>::new_copy(d_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_QUADOP_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose a (".p());
        self.a_matcher.describe_to(os);
        print_str(os, c") and b (".p());
        self.b_matcher.describe_to(os);
        print_str(os, c") and c (".p());
        self.c_matcher.describe_to(os);
        print_str(os, c") and d (".p());
        self.d_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"a".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.a_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_2.p().m() = string::with_value(c"b".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.b_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                {
                    *t_3.p().m() = string::with_value(c"c".p(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                },
                self.c_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_4, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, 3)),
                    {
                        *t_4.p().m() = string::with_value(c"d".p(), rt::zeroed!(allocator<i8>));
                        t_4.live()
                    },
                    self.d_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsQuadopMatcherVtable {
    pub destroy: unsafe fn(*mut IsQuadopMatcher),
    pub delete: unsafe fn(*mut IsQuadopMatcher),
    pub describe_to: unsafe fn(*const IsQuadopMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsQuadopMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsQuadopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_QUADOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsQuadopMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsQuadopMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTernopMatcher {
    pub base: TestNodeMatcher,
    pub lhs_matcher: Matcher<Ptr<Node>>,
    pub mid_matcher: Matcher<Ptr<Node>>,
    pub rhs_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsTernopMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsTernopMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.rhs_matcher.destroy();
        self.mid_matcher.destroy();
        self.lhs_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
        mid_matcher: Ptr<Matcher<Ptr<Node>>>,
        rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            lhs_matcher: <Matcher<Ptr<Node>>>::new_copy(lhs_matcher),
            mid_matcher: <Matcher<Ptr<Node>>>::new_copy(mid_matcher),
            rhs_matcher: <Matcher<Ptr<Node>>>::new_copy(rhs_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_TERNOP_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose lhs (".p());
        self.lhs_matcher.describe_to(os);
        print_str(os, c") and mid (".p());
        self.mid_matcher.describe_to(os);
        print_str(os, c") and rhs (".p());
        self.rhs_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"lhs".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.lhs_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_2.p().m() = string::with_value(c"mid".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.mid_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_3, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                    {
                        *t_3.p().m() = string::with_value(c"rhs".p(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    self.rhs_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsTernopMatcherVtable {
    pub destroy: unsafe fn(*mut IsTernopMatcher),
    pub delete: unsafe fn(*mut IsTernopMatcher),
    pub describe_to: unsafe fn(*const IsTernopMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsTernopMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsTernopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_TERNOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsTernopMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsTernopMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBinopMatcher {
    pub base: TestNodeMatcher,
    pub lhs_matcher: Matcher<Ptr<Node>>,
    pub rhs_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsBinopMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsBinopMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.rhs_matcher.destroy();
        self.lhs_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        opcode: IrOpcodeValue,
        lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
        rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(opcode),
            lhs_matcher: <Matcher<Ptr<Node>>>::new_copy(lhs_matcher),
            rhs_matcher: <Matcher<Ptr<Node>>>::new_copy(rhs_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_BINOP_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose lhs (".p());
        self.lhs_matcher.describe_to(os);
        print_str(os, c") and rhs (".p());
        self.rhs_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"lhs".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.lhs_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_2, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                    {
                        *t_2.p().m() = string::with_value(c"rhs".p(), rt::zeroed!(allocator<i8>));
                        t_2.live()
                    },
                    self.rhs_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsBinopMatcherVtable {
    pub destroy: unsafe fn(*mut IsBinopMatcher),
    pub delete: unsafe fn(*mut IsBinopMatcher),
    pub describe_to: unsafe fn(*const IsBinopMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsBinopMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsBinopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_BINOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsBinopMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsBinopMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringConcatMatcher {
    pub base: TestNodeMatcher,
    pub length_matcher: Matcher<Ptr<Node>>,
    pub lhs_matcher: Matcher<Ptr<Node>>,
    pub rhs_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsStringConcatMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsStringConcatMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.rhs_matcher.destroy();
        self.lhs_matcher.destroy();
        self.length_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(
        length_matcher: Ptr<Matcher<Ptr<Node>>>,
        lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
        rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::StringConcat),
            length_matcher: <Matcher<Ptr<Node>>>::new_copy(length_matcher),
            lhs_matcher: <Matcher<Ptr<Node>>>::new_copy(lhs_matcher),
            rhs_matcher: <Matcher<Ptr<Node>>>::new_copy(rhs_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_STRING_CONCAT_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose length (".p());
        self.length_matcher.describe_to(os);
        print_str(os, c") and lhs (".p());
        self.lhs_matcher.describe_to(os);
        print_str(os, c") and rhs (".p());
        self.rhs_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                {
                    *t.p().m() = string::with_value(c"length".p(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                self.length_matcher.p(),
                listener,
            )
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 1)),
                {
                    *t_2.p().m() = string::with_value(c"lhs".p(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                self.lhs_matcher.p(),
                listener,
            )
            && {
                rt::temp!(t_3, string);
                print_match_and_explain(
                    Ptr::to(&mut NodeProperties::get_value_input(node, 2)),
                    {
                        *t_3.p().m() = string::with_value(c"rhs".p(), rt::zeroed!(allocator<i8>));
                        t_3.live()
                    },
                    self.rhs_matcher.p(),
                    listener,
                )
            }
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsStringConcatMatcherVtable {
    pub destroy: unsafe fn(*mut IsStringConcatMatcher),
    pub delete: unsafe fn(*mut IsStringConcatMatcher),
    pub describe_to: unsafe fn(*const IsStringConcatMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsStringConcatMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsStringConcatMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_STRING_CONCAT_MATCHER_VTABLE: rt::Const<(rt::VTable<IsStringConcatMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsStringConcatMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnopMatcher {
    pub base: TestNodeMatcher,
    pub input_matcher: Matcher<Ptr<Node>>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsUnopMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsUnopMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.input_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(opcode: IrOpcodeValue, input_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self {
        let mut this =
            Self { base: TestNodeMatcher::new(opcode), input_matcher: <Matcher<Ptr<Node>>>::new_copy(input_matcher) };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_UNOP_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        TestNodeMatcher::describe_to(self, os);
        print_str(os, c" whose input (".p());
        self.input_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut NodeProperties::get_value_input(node, 0)),
                Ptr::to(&mut rt::scoped(string::with_value(c"input".p(), rt::zeroed!(allocator<i8>))).0),
                self.input_matcher.p(),
                listener,
            )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsUnopMatcherVtable {
    pub destroy: unsafe fn(*mut IsUnopMatcher),
    pub delete: unsafe fn(*mut IsUnopMatcher),
    pub describe_to: unsafe fn(*const IsUnopMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsUnopMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsUnopMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_UNOP_MATCHER_VTABLE: rt::Const<(rt::VTable<IsUnopMatcherVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: IsUnopMatcherVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
        describe_negation_to: |p0, p1| unsafe {
            Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
        },
        match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
    },
},));

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsParameterMatcher {
    pub base: TestNodeMatcher,
    pub index_matcher: Matcher<i32>,
}

#[cfg(feature = "unittests")]
rt::derives!(IsParameterMatcher, base: TestNodeMatcher);

#[cfg(feature = "unittests")]
impl IsParameterMatcher {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.index_matcher.destroy();
        TestNodeMatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn new(index_matcher: Ptr<Matcher<i32>>) -> Self {
        let mut this = Self {
            base: TestNodeMatcher::new(IrOpcodeValue::Parameter),
            index_matcher: <Matcher<i32>>::new_copy(index_matcher),
        };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(IS_PARAMETER_MATCHER_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(os, c"is a Parameter node with index(".p());
        self.index_matcher.describe_to(os);
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, node: Ptr<Node>, listener: Ptr<MatchResultListener>) -> bool {
        TestNodeMatcher::match_and_explain(self, node, listener)
            && print_match_and_explain(
                Ptr::to(&mut parameter_index_of(node.op())),
                Ptr::to(&mut rt::scoped(string::with_value(c"index".p(), rt::zeroed!(allocator<i8>))).0),
                self.index_matcher.p(),
                listener,
            )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsParameterMatcherVtable {
    pub destroy: unsafe fn(*mut IsParameterMatcher),
    pub delete: unsafe fn(*mut IsParameterMatcher),
    pub describe_to: unsafe fn(*const IsParameterMatcher, *mut ostream),
    pub describe_negation_to: unsafe fn(*const IsParameterMatcher, *mut ostream),
    pub match_and_explain: unsafe fn(*const IsParameterMatcher, *mut Node, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub static IS_PARAMETER_MATCHER_VTABLE: rt::Const<(rt::VTable<IsParameterMatcherVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: IsParameterMatcherVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            describe_to: |p0, p1| unsafe { (*p0).describe_to(Ptr::new(p1)) },
            describe_negation_to: |p0, p1| unsafe {
                Ptr::new(p0 as *mut MatcherDescriberInterface).describe_negation_to(Ptr::new(p1))
            },
            match_and_explain: |p0, p1, p2| unsafe { (*p0).match_and_explain(Ptr::new(p1), Ptr::new(p2)) },
        },
    },));

#[cfg(feature = "unittests")]
pub unsafe fn is_dead(ret: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()).cast::<TestNodeMatcher>(),
            TestNodeMatcher::new(IrOpcodeValue::Dead),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_unreachable(ret: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()).cast::<TestNodeMatcher>(),
            TestNodeMatcher::new(IrOpcodeValue::Unreachable),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_throw(ret: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()).cast::<TestNodeMatcher>(),
            TestNodeMatcher::new(IrOpcodeValue::Throw),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_start(ret: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()).cast::<TestNodeMatcher>(),
            TestNodeMatcher::new(IrOpcodeValue::Start),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_end(ret: Ptr<Matcher<Ptr<Node>>>, control0_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()).cast::<IsControl1Matcher>(),
            IsControl1Matcher::new(IrOpcodeValue::End, control0_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_end_with_control1_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    control0_matcher: Ptr<Matcher<Ptr<Node>>>,
    control1_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl2Matcher>()).cast::<IsControl2Matcher>(),
            IsControl2Matcher::new(IrOpcodeValue::End, control0_matcher, control1_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_end_with_control1_matcher_and_control2_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    control0_matcher: Ptr<Matcher<Ptr<Node>>>,
    control1_matcher: Ptr<Matcher<Ptr<Node>>>,
    control2_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl3Matcher>()).cast::<IsControl3Matcher>(),
            IsControl3Matcher::new(IrOpcodeValue::End, control0_matcher, control1_matcher, control2_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_branch(
    ret: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBranchMatcher>()).cast::<IsBranchMatcher>(),
            IsBranchMatcher::new(value_matcher, control_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_merge(
    ret: Ptr<Matcher<Ptr<Node>>>,
    control0_matcher: Ptr<Matcher<Ptr<Node>>>,
    control1_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl2Matcher>()).cast::<IsControl2Matcher>(),
            IsControl2Matcher::new(IrOpcodeValue::Merge, control0_matcher, control1_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_merge_with_control2_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    control0_matcher: Ptr<Matcher<Ptr<Node>>>,
    control1_matcher: Ptr<Matcher<Ptr<Node>>>,
    control2_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl3Matcher>()).cast::<IsControl3Matcher>(),
            IsControl3Matcher::new(IrOpcodeValue::Merge, control0_matcher, control1_matcher, control2_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_loop(
    ret: Ptr<Matcher<Ptr<Node>>>,
    control0_matcher: Ptr<Matcher<Ptr<Node>>>,
    control1_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl2Matcher>()).cast::<IsControl2Matcher>(),
            IsControl2Matcher::new(IrOpcodeValue::Loop, control0_matcher, control1_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_loop_with_control2_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    control0_matcher: Ptr<Matcher<Ptr<Node>>>,
    control1_matcher: Ptr<Matcher<Ptr<Node>>>,
    control2_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl3Matcher>()).cast::<IsControl3Matcher>(),
            IsControl3Matcher::new(IrOpcodeValue::Loop, control0_matcher, control1_matcher, control2_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_loop_exit_value(
    ret: Ptr<Matcher<Ptr<Node>>>,
    rep_matcher: Ptr<Matcher<MachineRepresentation>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsLoopExitValueMatcher>()).cast::<IsLoopExitValueMatcher>(),
            IsLoopExitValueMatcher::new(rep_matcher, value_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_if_true(ret: Ptr<Matcher<Ptr<Node>>>, control_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()).cast::<IsControl1Matcher>(),
            IsControl1Matcher::new(IrOpcodeValue::IfTrue, control_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_if_false(ret: Ptr<Matcher<Ptr<Node>>>, control_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()).cast::<IsControl1Matcher>(),
            IsControl1Matcher::new(IrOpcodeValue::IfFalse, control_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_if_success(ret: Ptr<Matcher<Ptr<Node>>>, control_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()).cast::<IsControl1Matcher>(),
            IsControl1Matcher::new(IrOpcodeValue::IfSuccess, control_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_switch(
    ret: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsSwitchMatcher>()).cast::<IsSwitchMatcher>(),
            IsSwitchMatcher::new(value_matcher, control_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_if_value(
    ret: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<IfValueParameters>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsIfValueMatcher>()).cast::<IsIfValueMatcher>(),
            IsIfValueMatcher::new(value_matcher, control_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_if_default(ret: Ptr<Matcher<Ptr<Node>>>, control_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsControl1Matcher>()).cast::<IsControl1Matcher>(),
            IsControl1Matcher::new(IrOpcodeValue::IfDefault, control_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_begin_region(ret: Ptr<Matcher<Ptr<Node>>>, effect_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBeginRegionMatcher>()).cast::<IsBeginRegionMatcher>(),
            IsBeginRegionMatcher::new(effect_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_finish_region(
    ret: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsFinishRegionMatcher>()).cast::<IsFinishRegionMatcher>(),
            IsFinishRegionMatcher::new(value_matcher, effect_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_return(
    ret: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsReturnMatcher>()).cast::<IsReturnMatcher>();
    p.construct(value_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_return2(
    ret: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsReturnMatcher>()).cast::<IsReturnMatcher>(),
            IsReturnMatcher::new(value_matcher, value2_matcher, effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_terminate(
    ret: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTerminateMatcher>()).cast::<IsTerminateMatcher>(),
            IsTerminateMatcher::new(effect_matcher, control_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_type_guard(
    ret: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTypeGuardMatcher>()).cast::<IsTypeGuardMatcher>(),
            IsTypeGuardMatcher::new(value_matcher, control_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_external_constant(ret: Ptr<Matcher<Ptr<Node>>>, value_matcher: Ptr<Matcher<ExternalReference>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher<ExternalReference>>())
                .cast::<IsConstantMatcher<ExternalReference>>(),
            IsConstantMatcher::<ExternalReference>::new(IrOpcodeValue::ExternalConstant, value_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_heap_constant(ret: Ptr<Matcher<Ptr<Node>>>, value: Handle_2<HeapObject>) {
    let a = rt::operator_new(size_of::<IsConstantMatcher<Handle_2<HeapObject>>>())
        .cast::<IsConstantMatcher<Handle_2<HeapObject>>>();
    rt::object!(Matcher<Handle_2<HeapObject>>, t = <Matcher<Handle_2<HeapObject>>>::construct_from_value(value));
    make_matcher(
        ret,
        rt::new_at(a, IsConstantMatcher::<Handle_2<HeapObject>>::new(IrOpcodeValue::HeapConstant, t)).base.base.p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_constant(ret: Ptr<Matcher<Ptr<Node>>>, value_matcher: Ptr<Matcher<i32>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher<i32>>()).cast::<IsConstantMatcher<i32>>(),
            IsConstantMatcher::<i32>::new(IrOpcodeValue::Int32Constant, value_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int64_constant(ret: Ptr<Matcher<Ptr<Node>>>, value_matcher: Ptr<Matcher<isize>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher<isize>>()).cast::<IsConstantMatcher<isize>>(),
            IsConstantMatcher::<isize>::new(IrOpcodeValue::Int64Constant, value_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float32_constant(ret: Ptr<Matcher<Ptr<Node>>>, value_matcher: Ptr<Matcher<f32>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher<f32>>()).cast::<IsConstantMatcher<f32>>(),
            IsConstantMatcher::<f32>::new(IrOpcodeValue::Float32Constant, value_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_constant(ret: Ptr<Matcher<Ptr<Node>>>, value_matcher: Ptr<Matcher<f64>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsFloat64ConstantMatcher>()).cast::<IsFloat64ConstantMatcher>(),
            IsFloat64ConstantMatcher::new(IrOpcodeValue::Float64Constant, value_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_constant(ret: Ptr<Matcher<Ptr<Node>>>, value_matcher: Ptr<Matcher<f64>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher<f64>>()).cast::<IsConstantMatcher<f64>>(),
            IsConstantMatcher::<f64>::new(IrOpcodeValue::NumberConstant, value_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_pointer_constant(ret: Ptr<Matcher<Ptr<Node>>>, value_matcher: Ptr<Matcher<isize>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsConstantMatcher<isize>>()).cast::<IsConstantMatcher<isize>>(),
            IsConstantMatcher::<isize>::new(IrOpcodeValue::PointerConstant, value_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_select(
    ret: Ptr<Matcher<Ptr<Node>>>,
    type_matcher: Ptr<Matcher<MachineRepresentation>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsSelectMatcher>()).cast::<IsSelectMatcher>(),
            IsSelectMatcher::new(type_matcher, value0_matcher, value1_matcher, value2_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_phi(
    ret: Ptr<Matcher<Ptr<Node>>>,
    type_matcher: Ptr<Matcher<MachineRepresentation>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    merge_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsPhiMatcher>()).cast::<IsPhiMatcher>(),
            IsPhiMatcher::new(type_matcher, value0_matcher, value1_matcher, merge_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_phi_with_merge_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    type_matcher: Ptr<Matcher<MachineRepresentation>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    merge_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsPhi2Matcher>()).cast::<IsPhi2Matcher>();
    p.construct(type_matcher, value0_matcher, value1_matcher, value2_matcher, merge_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_effect_phi(
    ret: Ptr<Matcher<Ptr<Node>>>,
    effect0_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect1_matcher: Ptr<Matcher<Ptr<Node>>>,
    merge_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsEffectPhiMatcher>()).cast::<IsEffectPhiMatcher>(),
            IsEffectPhiMatcher::new(effect0_matcher, effect1_matcher, merge_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_projection(
    ret: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<usize>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsProjectionMatcher>()).cast::<IsProjectionMatcher>(),
            IsProjectionMatcher::new(index_matcher, base_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_call(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsCallMatcher>()).cast::<IsCallMatcher>(),
            IsCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_call_with_control_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsCallMatcher>()).cast::<IsCallMatcher>(),
            IsCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_call_with_effect_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsCallMatcher>()).cast::<IsCallMatcher>(),
            IsCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_call_with_value3_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    value3_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    value_matchers.push_back_copy_2(value3_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsCallMatcher>()).cast::<IsCallMatcher>(),
            IsCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_call_with_value3_matcher_and_control_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    value3_matcher: Ptr<Matcher<Ptr<Node>>>,
    value4_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    value_matchers.push_back_copy_2(value3_matcher);
    value_matchers.push_back_copy_2(value4_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsCallMatcher>()).cast::<IsCallMatcher>(),
            IsCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_call_with_value3_matcher_and_effect_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    value3_matcher: Ptr<Matcher<Ptr<Node>>>,
    value4_matcher: Ptr<Matcher<Ptr<Node>>>,
    value5_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    value_matchers.push_back_copy_2(value3_matcher);
    value_matchers.push_back_copy_2(value4_matcher);
    value_matchers.push_back_copy_2(value5_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsCallMatcher>()).cast::<IsCallMatcher>(),
            IsCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_call_with_value3_matcher_and_value6_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    value3_matcher: Ptr<Matcher<Ptr<Node>>>,
    value4_matcher: Ptr<Matcher<Ptr<Node>>>,
    value5_matcher: Ptr<Matcher<Ptr<Node>>>,
    value6_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    value_matchers.push_back_copy_2(value3_matcher);
    value_matchers.push_back_copy_2(value4_matcher);
    value_matchers.push_back_copy_2(value5_matcher);
    value_matchers.push_back_copy_2(value6_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsCallMatcher>()).cast::<IsCallMatcher>(),
            IsCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_tail_call(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTailCallMatcher>()).cast::<IsTailCallMatcher>(),
            IsTailCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_tail_call_with_control_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTailCallMatcher>()).cast::<IsTailCallMatcher>(),
            IsTailCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_tail_call_with_effect_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    value3_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    value_matchers.push_back_copy_2(value3_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTailCallMatcher>()).cast::<IsTailCallMatcher>(),
            IsTailCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_tail_call_with_value4_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    value3_matcher: Ptr<Matcher<Ptr<Node>>>,
    value4_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    value_matchers.push_back_copy_2(value3_matcher);
    value_matchers.push_back_copy_2(value4_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTailCallMatcher>()).cast::<IsTailCallMatcher>(),
            IsTailCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_tail_call_with_value4_matcher_and_control_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    value3_matcher: Ptr<Matcher<Ptr<Node>>>,
    value4_matcher: Ptr<Matcher<Ptr<Node>>>,
    value5_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    value_matchers.push_back_copy_2(value3_matcher);
    value_matchers.push_back_copy_2(value4_matcher);
    value_matchers.push_back_copy_2(value5_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTailCallMatcher>()).cast::<IsTailCallMatcher>(),
            IsTailCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_tail_call_with_value4_matcher_and_effect_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    value3_matcher: Ptr<Matcher<Ptr<Node>>>,
    value4_matcher: Ptr<Matcher<Ptr<Node>>>,
    value5_matcher: Ptr<Matcher<Ptr<Node>>>,
    value6_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    value_matchers.push_back_copy_2(value3_matcher);
    value_matchers.push_back_copy_2(value4_matcher);
    value_matchers.push_back_copy_2(value5_matcher);
    value_matchers.push_back_copy_2(value6_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTailCallMatcher>()).cast::<IsTailCallMatcher>(),
            IsTailCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_tail_call_with_value4_matcher_and_value7_matcher(
    ret: Ptr<Matcher<Ptr<Node>>>,
    descriptor_matcher: Ptr<Matcher<Ptr<CallDescriptor>>>,
    value0_matcher: Ptr<Matcher<Ptr<Node>>>,
    value1_matcher: Ptr<Matcher<Ptr<Node>>>,
    value2_matcher: Ptr<Matcher<Ptr<Node>>>,
    value3_matcher: Ptr<Matcher<Ptr<Node>>>,
    value4_matcher: Ptr<Matcher<Ptr<Node>>>,
    value5_matcher: Ptr<Matcher<Ptr<Node>>>,
    value6_matcher: Ptr<Matcher<Ptr<Node>>>,
    value7_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    rt::scoped!(VectorNodeMatcher, value_matchers = VectorNodeMatcher::new());
    value_matchers.push_back_copy_2(value0_matcher);
    value_matchers.push_back_copy_2(value1_matcher);
    value_matchers.push_back_copy_2(value2_matcher);
    value_matchers.push_back_copy_2(value3_matcher);
    value_matchers.push_back_copy_2(value4_matcher);
    value_matchers.push_back_copy_2(value5_matcher);
    value_matchers.push_back_copy_2(value6_matcher);
    value_matchers.push_back_copy_2(value7_matcher);
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTailCallMatcher>()).cast::<IsTailCallMatcher>(),
            IsTailCallMatcher::new(descriptor_matcher, value_matchers.p(), effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_additive_safe_integer_add(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeAdditiveSafeIntegerAdd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_additive_safe_integer_subtract(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeAdditiveSafeIntegerSubtract,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_add(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberAdd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_bitwise_and(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberBitwiseAnd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_bitwise_or(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberBitwiseOr,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_bitwise_xor(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberBitwiseXor,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_divide(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberDivide,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_modulus(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberModulus,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_multiply(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberMultiply,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_pow(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberPow,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_shift_left(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberShiftLeft,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_shift_right(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberShiftRight,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_shift_right_logical(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberShiftRightLogical,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_subtract(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberSubtract,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_small_integer_add(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeSmallIntegerAdd,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_small_integer_subtract(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeSmallIntegerSubtract,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_equal(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberEqual,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_less_than(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberLessThan,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_number_less_than_or_equal(
    ret: Ptr<Matcher<Ptr<Node>>>,
    hint_matcher: Ptr<Matcher<NumberOperationHint>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsSpeculativeBinopMatcher>()).cast::<IsSpeculativeBinopMatcher>();
    p.construct(
        IrOpcodeValue::SpeculativeNumberLessThanOrEqual,
        hint_matcher,
        lhs_matcher,
        rhs_matcher,
        effect_matcher,
        control_matcher,
    );
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_string_concat(
    ret: Ptr<Matcher<Ptr<Node>>>,
    length_matcher: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsStringConcatMatcher>()).cast::<IsStringConcatMatcher>(),
            IsStringConcatMatcher::new(length_matcher, lhs_matcher, rhs_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_allocate(
    ret: Ptr<Matcher<Ptr<Node>>>,
    size_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsAllocateMatcher>()).cast::<IsAllocateMatcher>(),
            IsAllocateMatcher::new(size_matcher, effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_load_field(
    ret: Ptr<Matcher<Ptr<Node>>>,
    access_matcher: Ptr<Matcher<FieldAccess>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsLoadFieldMatcher>()).cast::<IsLoadFieldMatcher>(),
            IsLoadFieldMatcher::new(access_matcher, base_matcher, effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_store_field(
    ret: Ptr<Matcher<Ptr<Node>>>,
    access_matcher: Ptr<Matcher<FieldAccess>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsStoreFieldMatcher>()).cast::<IsStoreFieldMatcher>();
    p.construct(access_matcher, base_matcher, value_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_load_element(
    ret: Ptr<Matcher<Ptr<Node>>>,
    access_matcher: Ptr<Matcher<ElementAccess>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsLoadElementMatcher>()).cast::<IsLoadElementMatcher>();
    p.construct(access_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_store_element(
    ret: Ptr<Matcher<Ptr<Node>>>,
    access_matcher: Ptr<Matcher<ElementAccess>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsStoreElementMatcher>()).cast::<IsStoreElementMatcher>();
    p.construct(access_matcher, base_matcher, index_matcher, value_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_load(
    ret: Ptr<Matcher<Ptr<Node>>>,
    rep_matcher: Ptr<Matcher<MachineType>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsLoadMatcher>()).cast::<IsLoadMatcher>();
    p.construct(rep_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_unaligned_load(
    ret: Ptr<Matcher<Ptr<Node>>>,
    rep_matcher: Ptr<Matcher<MachineType>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsUnalignedLoadMatcher>()).cast::<IsUnalignedLoadMatcher>();
    p.construct(rep_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_load_from_object(
    ret: Ptr<Matcher<Ptr<Node>>>,
    rep_matcher: Ptr<Matcher<MachineType>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsLoadFromObjectMatcher>()).cast::<IsLoadFromObjectMatcher>();
    p.construct(rep_matcher, base_matcher, index_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_load_immutable(
    ret: Ptr<Matcher<Ptr<Node>>>,
    rep_matcher: Ptr<Matcher<MachineType>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsLoadImmutableMatcher>()).cast::<IsLoadImmutableMatcher>(),
            IsLoadImmutableMatcher::new(rep_matcher, base_matcher, index_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_store(
    ret: Ptr<Matcher<Ptr<Node>>>,
    rep_matcher: Ptr<Matcher<StoreRepresentation>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsStoreMatcher>()).cast::<IsStoreMatcher>();
    p.construct(rep_matcher, base_matcher, index_matcher, value_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_unaligned_store(
    ret: Ptr<Matcher<Ptr<Node>>>,
    rep_matcher: Ptr<Matcher<MachineRepresentation>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsUnalignedStoreMatcher>()).cast::<IsUnalignedStoreMatcher>();
    p.construct(rep_matcher, base_matcher, index_matcher, value_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_store_to_object(
    ret: Ptr<Matcher<Ptr<Node>>>,
    rep_matcher: Ptr<Matcher<ObjectAccess>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    index_matcher: Ptr<Matcher<Ptr<Node>>>,
    value_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    let p = rt::operator_new(size_of::<IsStoreToObjectMatcher>()).cast::<IsStoreToObjectMatcher>();
    p.construct(rep_matcher, base_matcher, index_matcher, value_matcher, effect_matcher, control_matcher);
    make_matcher(ret, p.cast());
}

#[cfg(feature = "unittests")]
pub unsafe fn is_stack_slot(ret: Ptr<Matcher<Ptr<Node>>>, rep_matcher: Ptr<Matcher<StackSlotRepresentation>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsStackSlotMatcher>()).cast::<IsStackSlotMatcher>(),
            IsStackSlotMatcher::new(rep_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_to_number(
    ret: Ptr<Matcher<Ptr<Node>>>,
    base_matcher: Ptr<Matcher<Ptr<Node>>>,
    context_matcher: Ptr<Matcher<Ptr<Node>>>,
    effect_matcher: Ptr<Matcher<Ptr<Node>>>,
    control_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsToNumberMatcher>()).cast::<IsToNumberMatcher>(),
            IsToNumberMatcher::new(base_matcher, context_matcher, effect_matcher, control_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_load_context_no_cell(
    ret: Ptr<Matcher<Ptr<Node>>>,
    access_matcher: Ptr<Matcher<ContextAccess>>,
    context_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsLoadContextNoCellMatcher>()).cast::<IsLoadContextNoCellMatcher>(),
            IsLoadContextNoCellMatcher::new(access_matcher, context_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_parameter(ret: Ptr<Matcher<Ptr<Node>>>, index_matcher: Ptr<Matcher<i32>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsParameterMatcher>()).cast::<IsParameterMatcher>(),
            IsParameterMatcher::new(index_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_load_frame_pointer(ret: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()).cast::<TestNodeMatcher>(),
            TestNodeMatcher::new(IrOpcodeValue::LoadFramePointer),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_load_parent_frame_pointer(ret: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<TestNodeMatcher>()).cast::<TestNodeMatcher>(),
            TestNodeMatcher::new(IrOpcodeValue::LoadParentFramePointer),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_pair_add(
    ret: Ptr<Matcher<Ptr<Node>>>,
    a_matcher: Ptr<Matcher<Ptr<Node>>>,
    b_matcher: Ptr<Matcher<Ptr<Node>>>,
    c_matcher: Ptr<Matcher<Ptr<Node>>>,
    d_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsQuadopMatcher>()).cast::<IsQuadopMatcher>(),
            IsQuadopMatcher::new(IrOpcodeValue::Int32PairAdd, a_matcher, b_matcher, c_matcher, d_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_pair_sub(
    ret: Ptr<Matcher<Ptr<Node>>>,
    a_matcher: Ptr<Matcher<Ptr<Node>>>,
    b_matcher: Ptr<Matcher<Ptr<Node>>>,
    c_matcher: Ptr<Matcher<Ptr<Node>>>,
    d_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsQuadopMatcher>()).cast::<IsQuadopMatcher>(),
            IsQuadopMatcher::new(IrOpcodeValue::Int32PairSub, a_matcher, b_matcher, c_matcher, d_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_pair_mul(
    ret: Ptr<Matcher<Ptr<Node>>>,
    a_matcher: Ptr<Matcher<Ptr<Node>>>,
    b_matcher: Ptr<Matcher<Ptr<Node>>>,
    c_matcher: Ptr<Matcher<Ptr<Node>>>,
    d_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsQuadopMatcher>()).cast::<IsQuadopMatcher>(),
            IsQuadopMatcher::new(IrOpcodeValue::Int32PairMul, a_matcher, b_matcher, c_matcher, d_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_pair_shl(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    mid_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTernopMatcher>()).cast::<IsTernopMatcher>(),
            IsTernopMatcher::new(IrOpcodeValue::Word32PairShl, lhs_matcher, mid_matcher, rhs_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_pair_shr(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    mid_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTernopMatcher>()).cast::<IsTernopMatcher>(),
            IsTernopMatcher::new(IrOpcodeValue::Word32PairShr, lhs_matcher, mid_matcher, rhs_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_pair_sar(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    mid_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsTernopMatcher>()).cast::<IsTernopMatcher>(),
            IsTernopMatcher::new(IrOpcodeValue::Word32PairSar, lhs_matcher, mid_matcher, rhs_matcher),
        )
        .cast(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_equal(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberEqual, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_less_than(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberLessThan, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_subtract(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberSubtract, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_multiply(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberMultiply, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_shift_left(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberShiftLeft, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_shift_right(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberShiftRight, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_shift_right_logical(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberShiftRightLogical, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_imul(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberImul, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_atan2(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberAtan2, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_max(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberMax, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_min(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberMin, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_pow(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::NumberPow, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_reference_equal(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::ReferenceEqual, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_and(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word32And, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_or(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word32Or, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_xor(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word32Xor, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_sar(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word32Sar, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_shl(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word32Shl, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_shr(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word32Shr, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_ror(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word32Ror, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_equal(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word32Equal, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word64_and(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word64And, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word64_or(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word64Or, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word64_xor(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word64Xor, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word64_sar(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word64Sar, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word64_shl(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word64Shl, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word64_shr(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word64Shr, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word64_equal(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Word64Equal, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_add_with_overflow(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int32AddWithOverflow, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_sub_with_overflow(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int32SubWithOverflow, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_add(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int32Add, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_div(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int32Div, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_sub(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int32Sub, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_mul(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int32Mul, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_mul_high(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int32MulHigh, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int32_less_than(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int32LessThan, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_uint32_less_than(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Uint32LessThan, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_uint32_less_than_or_equal(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Uint32LessThanOrEqual, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int64_add(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int64Add, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int64_div(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int64Div, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int64_sub(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int64Sub, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int64_mul(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int64Mul, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int64_mul_high(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int64MulHigh, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_int64_less_than(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Int64LessThan, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_uint64_less_than(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Uint64LessThan, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_js_add(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::JSAdd, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_js_parse_int(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::JSParseInt, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float32_equal(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float32Equal, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float32_less_than(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float32LessThan, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float32_less_than_or_equal(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float32LessThanOrEqual, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_max(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float64Max, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_min(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float64Min, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_add(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float64Add, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_sub(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float64Sub, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_mul(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float64Mul, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_insert_low_word32(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float64InsertLowWord32, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_insert_high_word32(
    ret: Ptr<Matcher<Ptr<Node>>>,
    lhs_matcher: Ptr<Matcher<Ptr<Node>>>,
    rhs_matcher: Ptr<Matcher<Ptr<Node>>>,
) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsBinopMatcher>()).cast::<IsBinopMatcher>(),
            IsBinopMatcher::new(IrOpcodeValue::Float64InsertHighWord32, lhs_matcher, rhs_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_boolean_not(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::BooleanNot, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_bitcast_word_to_tagged(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::BitcastWordToTagged, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_truncate_float64_to_word32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::TruncateFloat64ToWord32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_change_float64_to_int32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ChangeFloat64ToInt32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_change_float64_to_uint32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ChangeFloat64ToUint32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_change_int32_to_float64(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ChangeInt32ToFloat64, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_change_int32_to_int64(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ChangeInt32ToInt64, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_change_uint32_to_float64(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ChangeUint32ToFloat64, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_change_uint32_to_uint64(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ChangeUint32ToUint64, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_truncate_float64_to_float32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::TruncateFloat64ToFloat32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_truncate_int64_to_int32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::TruncateInt64ToInt32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float32_abs(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float32Abs, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float32_neg(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float32Neg, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_abs(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float64Abs, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_neg(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float64Neg, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_sqrt(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float64Sqrt, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_round_down(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float64RoundDown, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_round_truncate(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float64RoundTruncate, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_round_ties_away(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float64RoundTiesAway, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_extract_low_word32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float64ExtractLowWord32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_float64_extract_high_word32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Float64ExtractHighWord32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_abs(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberAbs, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_acos(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberAcos, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_acosh(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberAcosh, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_asin(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberAsin, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_asinh(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberAsinh, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_atan(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberAtan, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_atanh(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberAtanh, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_ceil(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberCeil, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_clz32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberClz32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_cbrt(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberCbrt, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_cos(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberCos, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_cosh(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberCosh, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_exp(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberExp, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_expm1(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberExpm1, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_floor(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberFloor, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_fround(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberFround, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_log(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberLog, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_log1p(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberLog1p, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_log10(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberLog10, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_log2(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberLog2, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_round(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberRound, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_sign(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberSign, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_sin(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberSin, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_sinh(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberSinh, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_sqrt(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberSqrt, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_tan(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberTan, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_tanh(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberTanh, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_trunc(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberTrunc, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_to_boolean(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberToBoolean, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_to_int32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberToInt32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_to_uint32(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberToUint32, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_plain_primitive_to_number(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::PlainPrimitiveToNumber, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_object_is_finite_number(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsFiniteNumber, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_is_finite(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberIsFinite, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_object_is_integer(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsInteger, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_object_is_safe_integer(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsSafeInteger, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_object_is_nan(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsNaN, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_number_is_nan(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::NumberIsNaN, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_object_is_receiver(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsReceiver, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_object_is_smi(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsSmi, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_object_is_undetectable(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::ObjectIsUndetectable, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_string_from_single_char_code(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::StringFromSingleCharCode, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_string_length(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::StringLength, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_clz(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Word32Clz, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_ctz(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Word32Ctz, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_popcnt(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Word32Popcnt, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_word32_reverse_bytes(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::Word32ReverseBytes, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_speculative_to_number(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::SpeculativeToNumber, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

/// Special-case Bitcast operators which are disabled when ENABLE_VERIFY_CSA is
/// not enabled.
#[cfg(feature = "unittests")]
pub unsafe fn is_bitcast_tagged_to_word(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::BitcastTaggedToWord, input_matcher),
        )
        .base
        .base
        .p(),
    );
}

#[cfg(feature = "unittests")]
pub unsafe fn is_bitcast_word_to_tagged_signed(ret: Ptr<Matcher<Ptr<Node>>>, input_matcher: Ptr<Matcher<Ptr<Node>>>) {
    make_matcher(
        ret,
        rt::new_at(
            rt::operator_new(size_of::<IsUnopMatcher>()).cast::<IsUnopMatcher>(),
            IsUnopMatcher::new(IrOpcodeValue::BitcastWordToTaggedSigned, input_matcher),
        )
        .base
        .base
        .p(),
    );
}
