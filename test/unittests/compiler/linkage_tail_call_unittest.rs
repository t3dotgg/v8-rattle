// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/linkage-tail-call-unittest.cc

use crate::lib::memory::{
    UniquePtrLinkageTailCallDifferingReturnTest, UniquePtrLinkageTailCallEmptyToEmptyTest,
    UniquePtrLinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest,
    UniquePtrLinkageTailCallMatchingStackParametersExtraCalleeRegistersTest,
    UniquePtrLinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest,
    UniquePtrLinkageTailCallMatchingStackParametersExtraCallerRegistersTest,
    UniquePtrLinkageTailCallMatchingStackParametersTest,
    UniquePtrLinkageTailCallMoreRegisterAndStackParametersCalleeTest,
    UniquePtrLinkageTailCallMoreRegisterAndStackParametersCallerTest,
    UniquePtrLinkageTailCallMoreRegisterParametersCalleeTest, UniquePtrLinkageTailCallMoreRegisterParametersCallerTest,
    UniquePtrLinkageTailCallNonMatchingStackParametersTest, UniquePtrLinkageTailCallSameReturnTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::flags::Flags;
use crate::src::base::macros::arraysize_2;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::LocationSignature;
use crate::src::codegen::x64::register_x64::{Register, argument_padding_slots};
use crate::src::common::globals::{INVALID_WASM_SIGNATURE_HASH, kDontAdaptArgumentsSentinel};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, call_descriptor_of};
use crate::src::compiler::linkage::{
    CallDescriptor, CallDescriptorFlag, CallDescriptorKind, NO_CALLEE_SAVED, NO_CALLEE_SAVED_FP,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::{Operator, OperatorProperty};
use crate::src::sandbox::code_entrypoint_tag::CODE_ENTRYPOINT_TAG_FOR_TESTING;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_linkage_tail_call;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall {
    pub base: TestWithZone,
}

impl LinkageTailCall {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithZone::destroy(this as *mut TestWithZone); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithZone::construct(this as *mut TestWithZone);
        *(this as *mut *const rt::Table) = rt::table!(LINKAGE_TAIL_CALL_VTABLE);
    }

    #[inline]
    pub unsafe fn new_standard_call_descriptor(
        this: *mut Self,
        locations: *mut LocationSignature,
    ) -> *mut CallDescriptor {
        let mut stack_arguments: usize = 0;
        for i in 0..LocationSignature::parameter_count(locations) {
            if LocationSignature::get_param(locations, i).is_caller_frame_slot() {
                stack_arguments = stack_arguments.wrapping_add(1);
            }
        }
        let mut stack_returns: usize = 0;
        for i in 0..LocationSignature::return_count(locations) {
            if LocationSignature::get_return(locations, i).is_caller_frame_slot() {
                stack_returns = stack_returns.wrapping_add(1);
            }
        }
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved
        // callee-saved fp
        // debug name
        // allocatable_registers
        Zone::make_call_descriptor_2(
            TestWithZone::zone(this as *mut TestWithZone),
            CallDescriptorKind::CallCodeObject,
            CODE_ENTRYPOINT_TAG_FOR_TESTING,
            MachineType::AnyTagged(),
            LinkageLocation::for_any_register(MachineType::Pointer()),
            locations,
            stack_arguments,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            NO_CALLEE_SAVED,
            NO_CALLEE_SAVED_FP,
            <Flags<CallDescriptorFlag, u32>>::from_flag_call_descriptor_flag(
                /* flags, */ CallDescriptorFlag::NoFlags,
            ),
            c"test-tail-call".as_ptr(),
            RegListBase::<Register>::new(),
            stack_returns,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    #[inline]
    pub unsafe fn stack_location(this: *mut Self, loc: i32) -> LinkageLocation {
        LinkageLocation::for_caller_frame_slot(loc.wrapping_neg(), MachineType::Pointer())
    }

    #[inline]
    pub unsafe fn register_location(this: *mut Self, loc: i32) -> LinkageLocation {
        LinkageLocation::for_register(loc, MachineType::Pointer())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallVtable {
    pub destroy: unsafe fn(*mut LinkageTailCall),
    pub delete: unsafe fn(*mut LinkageTailCall),
    pub set_up: unsafe fn(*mut LinkageTailCall),
    pub tear_down: unsafe fn(*mut LinkageTailCall),
    pub test_body: unsafe fn(*mut LinkageTailCall),
    pub setup: unsafe fn(*mut LinkageTailCall) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_VTABLE: rt::Const<(rt::VTable<LinkageTailCallVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallVtable {
        destroy: LinkageTailCall::destroy,
        delete: |p0| unsafe {
            LinkageTailCall::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallEmptyToEmptyTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallEmptyToEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut locations = LocationSignature::new(0, 0, std::ptr::null::<LinkageLocation>());
        let desc = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let op = CommonOperatorBuilder::call(common, desc);
        let node =
            Node::make(TestWithZone::zone(this as *mut TestWithZone), 1, op, 0, std::ptr::null::<*mut Node>(), false);
        let callee = call_descriptor_of(Node::op(node));
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(desc, callee)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        74,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc->CanTailCall(callee)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(callee, desc);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"EmptyToEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                67,
            ))
            .0,
            get_type_id_linkage_tail_call(),
            SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                67,
            ),
            UniquePtrLinkageTailCallEmptyToEmptyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<LinkageTailCallEmptyToEmptyTest>,
                    UniquePtrLinkageTailCallEmptyToEmptyTest,
                >(
                    TestFactoryImpl::<LinkageTailCallEmptyToEmptyTest>::new_linkage_tail_call_empty_to_empty_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCallEmptyToEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) = rt::table!(LINKAGE_TAIL_CALL_EMPTY_TO_EMPTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallEmptyToEmptyTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallEmptyToEmptyTest),
    pub delete: unsafe fn(*mut LinkageTailCallEmptyToEmptyTest),
    pub set_up: unsafe fn(*mut LinkageTailCallEmptyToEmptyTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallEmptyToEmptyTest),
    pub test_body: unsafe fn(*mut LinkageTailCallEmptyToEmptyTest),
    pub setup: unsafe fn(*mut LinkageTailCallEmptyToEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_EMPTY_TO_EMPTY_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallEmptyToEmptyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallEmptyToEmptyTestVtable {
        destroy: LinkageTailCallEmptyToEmptyTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallEmptyToEmptyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallEmptyToEmptyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallSameReturnTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallSameReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 1] =
            [LinkageTailCall::register_location(this as *mut LinkageTailCall, 0)];
        let mut locations1 = LocationSignature::new(1, 0, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let op = CommonOperatorBuilder::call(common, desc2);
        let node =
            Node::make(TestWithZone::zone(this as *mut TestWithZone), 1, op, 0, std::ptr::null::<*mut Node>(), false);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        92,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_SAME_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_same_return_test_test_info() {
    *LINKAGE_TAIL_CALL_SAME_RETURN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SameReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                80,
            ))
            .0,
            get_type_id_linkage_tail_call(),
            SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                80,
            ),
            UniquePtrLinkageTailCallSameReturnTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<LinkageTailCallSameReturnTest>,
                    UniquePtrLinkageTailCallSameReturnTest,
                >(
                    TestFactoryImpl::<LinkageTailCallSameReturnTest>::new_linkage_tail_call_same_return_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCallSameReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) = rt::table!(LINKAGE_TAIL_CALL_SAME_RETURN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallSameReturnTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallSameReturnTest),
    pub delete: unsafe fn(*mut LinkageTailCallSameReturnTest),
    pub set_up: unsafe fn(*mut LinkageTailCallSameReturnTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallSameReturnTest),
    pub test_body: unsafe fn(*mut LinkageTailCallSameReturnTest),
    pub setup: unsafe fn(*mut LinkageTailCallSameReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_SAME_RETURN_TEST_VTABLE: rt::Const<(rt::VTable<LinkageTailCallSameReturnTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LinkageTailCallSameReturnTestVtable {
            destroy: LinkageTailCallSameReturnTest::destroy,
            delete: |p0| unsafe {
                LinkageTailCallSameReturnTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LinkageTailCallSameReturnTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallDifferingReturnTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallDifferingReturnTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array1: [LinkageLocation; 1] =
            [LinkageTailCall::register_location(this as *mut LinkageTailCall, 0)];
        let mut locations1 = LocationSignature::new(1, 0, &raw mut location_array1 as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 1] =
            [LinkageTailCall::register_location(this as *mut LinkageTailCall, 1)];
        let mut locations2 = LocationSignature::new(1, 0, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let op = CommonOperatorBuilder::call(common, desc2);
        let node =
            Node::make(TestWithZone::zone(this as *mut TestWithZone), 1, op, 0, std::ptr::null::<*mut Node>(), false);
        expect_false_4!(
            CallDescriptor::can_tail_call(desc1, call_descriptor_of(Node::op(node))),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))"
        );
    }
}

pub static LINKAGE_TAIL_CALL_DIFFERING_RETURN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_differing_return_test_test_info() {
    *LINKAGE_TAIL_CALL_DIFFERING_RETURN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DifferingReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                98,
            ))
            .0,
            get_type_id_linkage_tail_call(),
            SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                98,
            ),
            UniquePtrLinkageTailCallDifferingReturnTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<LinkageTailCallDifferingReturnTest>,
                    UniquePtrLinkageTailCallDifferingReturnTest,
                >(
                    TestFactoryImpl::<LinkageTailCallDifferingReturnTest>::new_linkage_tail_call_differing_return_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCallDifferingReturnTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) = rt::table!(LINKAGE_TAIL_CALL_DIFFERING_RETURN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallDifferingReturnTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallDifferingReturnTest),
    pub delete: unsafe fn(*mut LinkageTailCallDifferingReturnTest),
    pub set_up: unsafe fn(*mut LinkageTailCallDifferingReturnTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallDifferingReturnTest),
    pub test_body: unsafe fn(*mut LinkageTailCallDifferingReturnTest),
    pub setup: unsafe fn(*mut LinkageTailCallDifferingReturnTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_DIFFERING_RETURN_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallDifferingReturnTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallDifferingReturnTestVtable {
        destroy: LinkageTailCallDifferingReturnTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallDifferingReturnTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallDifferingReturnTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterParametersCalleeTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallMoreRegisterParametersCalleeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array1: [LinkageLocation; 1] =
            [LinkageTailCall::register_location(this as *mut LinkageTailCall, 0)];
        let mut locations1 = LocationSignature::new(1, 0, &raw mut location_array1 as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 2] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
        ];
        let mut locations2 = LocationSignature::new(1, 1, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let op = CommonOperatorBuilder::call(common, desc2);
        let node =
            Node::make(TestWithZone::zone(this as *mut TestWithZone), 1, op, 0, std::ptr::null::<*mut Node>(), false);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        131,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLEE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_more_register_parameters_callee_test_test_info() {
    *LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLEE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MoreRegisterParametersCallee".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 116)).0, get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 116), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 116), UniquePtrLinkageTailCallMoreRegisterParametersCalleeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LinkageTailCallMoreRegisterParametersCalleeTest>, UniquePtrLinkageTailCallMoreRegisterParametersCalleeTest>(TestFactoryImpl::<LinkageTailCallMoreRegisterParametersCalleeTest>::new_linkage_tail_call_more_register_parameters_callee_test())).0) as *mut TestFactoryBase)
    };
}

impl LinkageTailCallMoreRegisterParametersCalleeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) = rt::table!(LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLEE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterParametersCalleeTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCalleeTest),
    pub delete: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCalleeTest),
    pub set_up: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCalleeTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCalleeTest),
    pub test_body: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCalleeTest),
    pub setup: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCalleeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLEE_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallMoreRegisterParametersCalleeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallMoreRegisterParametersCalleeTestVtable {
        destroy: LinkageTailCallMoreRegisterParametersCalleeTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallMoreRegisterParametersCalleeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallMoreRegisterParametersCalleeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterParametersCallerTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallMoreRegisterParametersCallerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array1: [LinkageLocation; 2] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
        ];
        let mut locations1 = LocationSignature::new(1, 1, &raw mut location_array1 as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 1] =
            [LinkageTailCall::register_location(this as *mut LinkageTailCall, 0)];
        let mut locations2 = LocationSignature::new(1, 0, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let op = CommonOperatorBuilder::call(common, desc2);
        let node =
            Node::make(TestWithZone::zone(this as *mut TestWithZone), 1, op, 0, std::ptr::null::<*mut Node>(), false);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        152,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_more_register_parameters_caller_test_test_info() {
    *LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MoreRegisterParametersCaller".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 137)).0, get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 137), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 137), UniquePtrLinkageTailCallMoreRegisterParametersCallerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LinkageTailCallMoreRegisterParametersCallerTest>, UniquePtrLinkageTailCallMoreRegisterParametersCallerTest>(TestFactoryImpl::<LinkageTailCallMoreRegisterParametersCallerTest>::new_linkage_tail_call_more_register_parameters_caller_test())).0) as *mut TestFactoryBase)
    };
}

impl LinkageTailCallMoreRegisterParametersCallerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) = rt::table!(LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterParametersCallerTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCallerTest),
    pub delete: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCallerTest),
    pub set_up: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCallerTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCallerTest),
    pub test_body: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCallerTest),
    pub setup: unsafe fn(*mut LinkageTailCallMoreRegisterParametersCallerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLER_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallMoreRegisterParametersCallerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallMoreRegisterParametersCallerTestVtable {
        destroy: LinkageTailCallMoreRegisterParametersCallerTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallMoreRegisterParametersCallerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallMoreRegisterParametersCallerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterAndStackParametersCalleeTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallMoreRegisterAndStackParametersCalleeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array1: [LinkageLocation; 1] =
            [LinkageTailCall::register_location(this as *mut LinkageTailCall, 0)];
        let mut locations1 = LocationSignature::new(1, 0, &raw mut location_array1 as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 4] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 1),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 1),
        ];
        let mut locations2 = LocationSignature::new(1, 3, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let op = CommonOperatorBuilder::call(common, desc2);
        let node =
            Node::make(TestWithZone::zone(this as *mut TestWithZone), 1, op, 0, std::ptr::null::<*mut Node>(), false);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        173,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        // We might need to add padding slots to the callee arguments.
        let expected: i32 = 1i32.wrapping_add(argument_padding_slots(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &raw const expected,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLEE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_more_register_and_stack_parameters_callee_test_test_info() {
    *LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLEE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MoreRegisterAndStackParametersCallee".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 158)).0, get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 158), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 158), UniquePtrLinkageTailCallMoreRegisterAndStackParametersCalleeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LinkageTailCallMoreRegisterAndStackParametersCalleeTest>, UniquePtrLinkageTailCallMoreRegisterAndStackParametersCalleeTest>(TestFactoryImpl::<LinkageTailCallMoreRegisterAndStackParametersCalleeTest>::new_linkage_tail_call_more_register_and_stack_parameters_callee_test())).0) as *mut TestFactoryBase)
    };
}

impl LinkageTailCallMoreRegisterAndStackParametersCalleeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            rt::table!(LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLEE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterAndStackParametersCalleeTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCalleeTest),
    pub delete: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCalleeTest),
    pub set_up: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCalleeTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCalleeTest),
    pub test_body: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCalleeTest),
    pub setup:
        unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCalleeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLEE_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallMoreRegisterAndStackParametersCalleeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallMoreRegisterAndStackParametersCalleeTestVtable {
        destroy: LinkageTailCallMoreRegisterAndStackParametersCalleeTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallMoreRegisterAndStackParametersCalleeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallMoreRegisterAndStackParametersCalleeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterAndStackParametersCallerTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallMoreRegisterAndStackParametersCallerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 4] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 1),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = LocationSignature::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 1] =
            [LinkageTailCall::register_location(this as *mut LinkageTailCall, 0)];
        let mut locations2 = LocationSignature::new(1, 0, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let op = CommonOperatorBuilder::call(common, desc2);
        let node =
            Node::make(TestWithZone::zone(this as *mut TestWithZone), 1, op, 0, std::ptr::null::<*mut Node>(), false);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        196,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        // We might need to drop padding slots from the caller's arguments.
        let expected: i32 = -1 - argument_padding_slots(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &raw const expected,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_more_register_and_stack_parameters_caller_test_test_info() {
    *LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLER_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MoreRegisterAndStackParametersCaller".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 181)).0, get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 181), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 181), UniquePtrLinkageTailCallMoreRegisterAndStackParametersCallerTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LinkageTailCallMoreRegisterAndStackParametersCallerTest>, UniquePtrLinkageTailCallMoreRegisterAndStackParametersCallerTest>(TestFactoryImpl::<LinkageTailCallMoreRegisterAndStackParametersCallerTest>::new_linkage_tail_call_more_register_and_stack_parameters_caller_test())).0) as *mut TestFactoryBase)
    };
}

impl LinkageTailCallMoreRegisterAndStackParametersCallerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            rt::table!(LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterAndStackParametersCallerTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCallerTest),
    pub delete: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCallerTest),
    pub set_up: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCallerTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCallerTest),
    pub test_body: unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCallerTest),
    pub setup:
        unsafe fn(*mut LinkageTailCallMoreRegisterAndStackParametersCallerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLER_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallMoreRegisterAndStackParametersCallerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallMoreRegisterAndStackParametersCallerTestVtable {
        destroy: LinkageTailCallMoreRegisterAndStackParametersCallerTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallMoreRegisterAndStackParametersCallerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallMoreRegisterAndStackParametersCallerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallMatchingStackParametersTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 4] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 3),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 2),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = LocationSignature::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let p0 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 4] = [p0, p1, p2, p3];
        let op = CommonOperatorBuilder::call(common, desc2);
        let node = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            1,
            op,
            arraysize_2!(parameters),
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        224,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MatchingStackParameters".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 204)).0, get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 204), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 204), UniquePtrLinkageTailCallMatchingStackParametersTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LinkageTailCallMatchingStackParametersTest>, UniquePtrLinkageTailCallMatchingStackParametersTest>(TestFactoryImpl::<LinkageTailCallMatchingStackParametersTest>::new_linkage_tail_call_matching_stack_parameters_test())).0) as *mut TestFactoryBase)
    };
}

impl LinkageTailCallMatchingStackParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) = rt::table!(LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallMatchingStackParametersTest),
    pub delete: unsafe fn(*mut LinkageTailCallMatchingStackParametersTest),
    pub set_up: unsafe fn(*mut LinkageTailCallMatchingStackParametersTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallMatchingStackParametersTest),
    pub test_body: unsafe fn(*mut LinkageTailCallMatchingStackParametersTest),
    pub setup: unsafe fn(*mut LinkageTailCallMatchingStackParametersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallMatchingStackParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallMatchingStackParametersTestVtable {
        destroy: LinkageTailCallMatchingStackParametersTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallMatchingStackParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallMatchingStackParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallNonMatchingStackParametersTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallNonMatchingStackParametersTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 4] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 3),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 2),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = LocationSignature::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let p0 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 4] = [p0, p1, p2, p3];
        let op = CommonOperatorBuilder::call(common, desc2);
        let node = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            1,
            op,
            arraysize_2!(parameters),
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        250,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_NON_MATCHING_STACK_PARAMETERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_non_matching_stack_parameters_test_test_info() {
    *LINKAGE_TAIL_CALL_NON_MATCHING_STACK_PARAMETERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"NonMatchingStackParameters".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 230)).0, get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 230), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 230), UniquePtrLinkageTailCallNonMatchingStackParametersTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LinkageTailCallNonMatchingStackParametersTest>, UniquePtrLinkageTailCallNonMatchingStackParametersTest>(TestFactoryImpl::<LinkageTailCallNonMatchingStackParametersTest>::new_linkage_tail_call_non_matching_stack_parameters_test())).0) as *mut TestFactoryBase)
    };
}

impl LinkageTailCallNonMatchingStackParametersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) = rt::table!(LINKAGE_TAIL_CALL_NON_MATCHING_STACK_PARAMETERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallNonMatchingStackParametersTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallNonMatchingStackParametersTest),
    pub delete: unsafe fn(*mut LinkageTailCallNonMatchingStackParametersTest),
    pub set_up: unsafe fn(*mut LinkageTailCallNonMatchingStackParametersTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallNonMatchingStackParametersTest),
    pub test_body: unsafe fn(*mut LinkageTailCallNonMatchingStackParametersTest),
    pub setup: unsafe fn(*mut LinkageTailCallNonMatchingStackParametersTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_NON_MATCHING_STACK_PARAMETERS_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallNonMatchingStackParametersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallNonMatchingStackParametersTestVtable {
        destroy: LinkageTailCallNonMatchingStackParametersTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallNonMatchingStackParametersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallNonMatchingStackParametersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCallerRegistersTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallMatchingStackParametersExtraCallerRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 3),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 2),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 1),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = LocationSignature::new(1, 5, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let p0 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 4] = [p0, p1, p2, p3];
        let op = CommonOperatorBuilder::call(common, desc2);
        let node = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            1,
            op,
            arraysize_2!(parameters),
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        277,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        279,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_extra_caller_registers_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MatchingStackParametersExtraCallerRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                256,
            ))
            .0,
            get_type_id_linkage_tail_call(),
            SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                256,
            ),
            UniquePtrLinkageTailCallMatchingStackParametersExtraCallerRegistersTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<LinkageTailCallMatchingStackParametersExtraCallerRegistersTest>,
                        UniquePtrLinkageTailCallMatchingStackParametersExtraCallerRegistersTest,
                    >(TestFactoryImpl::<
                        LinkageTailCallMatchingStackParametersExtraCallerRegistersTest,
                    >::new_linkage_tail_call_matching_stack_parameters_extra_caller_registers_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCallMatchingStackParametersExtraCallerRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            rt::table!(LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCallerRegistersTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersTest),
    pub delete: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersTest),
    pub set_up: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersTest),
    pub test_body: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersTest),
    pub setup: unsafe fn(
        *mut LinkageTailCallMatchingStackParametersExtraCallerRegistersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallMatchingStackParametersExtraCallerRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallMatchingStackParametersExtraCallerRegistersTestVtable {
        destroy: LinkageTailCallMatchingStackParametersExtraCallerRegistersTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallMatchingStackParametersExtraCallerRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallMatchingStackParametersExtraCallerRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 3),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 2),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 1),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = LocationSignature::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let p0 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p4 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 3, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 5] = [p0, p1, p2, p3, p4];
        let op = CommonOperatorBuilder::call(common, desc2);
        let node = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            1,
            op,
            arraysize_2!(parameters),
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        305,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_extra_callee_registers_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MatchingStackParametersExtraCalleeRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                283,
            ))
            .0,
            get_type_id_linkage_tail_call(),
            SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                283,
            ),
            UniquePtrLinkageTailCallMatchingStackParametersExtraCalleeRegistersTest::release(
                &mut rt::scoped(
                    make_unique::<
                        TestFactoryImpl<LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest>,
                        UniquePtrLinkageTailCallMatchingStackParametersExtraCalleeRegistersTest,
                    >(TestFactoryImpl::<
                        LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest,
                    >::new_linkage_tail_call_matching_stack_parameters_extra_callee_registers_test(
                    )),
                )
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            rt::table!(LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCalleeRegistersTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest),
    pub delete: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest),
    pub set_up: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest),
    pub test_body: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest),
    pub setup: unsafe fn(
        *mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallMatchingStackParametersExtraCalleeRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallMatchingStackParametersExtraCalleeRegistersTestVtable {
        destroy: LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 3),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 2),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 1),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 4),
        ];
        let mut locations1 = LocationSignature::new(1, 5, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut locations2 = LocationSignature::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let p0 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p4 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 3, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 5] = [p0, p1, p2, p3, p4];
        let op = CommonOperatorBuilder::call(common, desc2);
        let node = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            1,
            op,
            arraysize_2!(parameters),
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        333,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        // We might need to add padding slots to the callee arguments.
        let expected = argument_padding_slots(1).wrapping_sub(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &raw const expected,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_AND_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_extra_caller_registers_and_stack_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_AND_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MatchingStackParametersExtraCallerRegistersAndStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 311)).0, get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 311), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 311), UniquePtrLinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest>, UniquePtrLinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest>(TestFactoryImpl::<LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest>::new_linkage_tail_call_matching_stack_parameters_extra_caller_registers_and_stack_test())).0) as *mut TestFactoryBase)
    };
}

impl LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            rt::table!(LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_AND_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest),
    pub delete: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest),
    pub set_up: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest),
    pub test_body: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest),
    pub setup: unsafe fn(
        *mut LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_AND_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTestVtable {
        destroy: LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest {
    pub base: LinkageTailCall,
}

impl LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 3),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 2),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 0),
            LinkageTailCall::register_location(this as *mut LinkageTailCall, 1),
            LinkageTailCall::stack_location(this as *mut LinkageTailCall, 4),
        ];
        let mut locations1 = LocationSignature::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut locations2 = LocationSignature::new(1, 5, &raw mut location_array as *const LinkageLocation);
        let desc2 = LinkageTailCall::new_standard_call_descriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common = CommonOperatorBuilder::construct(TestWithZone::zone(this as *mut TestWithZone)));
        let p0 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p4 = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            0,
            CommonOperatorBuilder::parameter(common, 3, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 5] = [p0, p1, p2, p3, p4];
        let op = CommonOperatorBuilder::call(common, desc2);
        let node = Node::make(
            TestWithZone::zone(this as *mut TestWithZone),
            1,
            op,
            arraysize_2!(parameters),
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(CallDescriptor::can_tail_call(
                        desc1,
                        call_descriptor_of(Node::op(node))
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc"),
                        363,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        let stack_param_delta = CallDescriptor::get_stack_parameter_delta(desc2, desc1);
        // We might need to drop padding slots from the caller's arguments.
        let expected: i32 = 1i32.wrapping_sub(argument_padding_slots(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &raw const expected,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_AND_STACK_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_extra_callee_registers_and_stack_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_AND_STACK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MatchingStackParametersExtraCalleeRegistersAndStack".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 341)).0, get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 341), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(), 341), UniquePtrLinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest>, UniquePtrLinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest>(TestFactoryImpl::<LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest>::new_linkage_tail_call_matching_stack_parameters_extra_callee_registers_and_stack_test())).0) as *mut TestFactoryBase)
    };
}

impl LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LinkageTailCall::construct(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            rt::table!(LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_AND_STACK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LinkageTailCall::destroy(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTestVtable {
    pub destroy: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest),
    pub delete: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest),
    pub set_up: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest),
    pub tear_down: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest),
    pub test_body: unsafe fn(*mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest),
    pub setup: unsafe fn(
        *mut LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_AND_STACK_TEST_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTestVtable {
        destroy: LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest::destroy,
        delete: |p0| unsafe {
            LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
