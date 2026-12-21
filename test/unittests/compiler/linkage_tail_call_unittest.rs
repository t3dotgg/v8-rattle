// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/linkage-tail-call-unittest.cc

use std::ptr;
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
use crate::src::base::flags::Flags;
use crate::src::base::macros::arraysize_2;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::LocationSignature;
use crate::src::codegen::x64::register_x64::argument_padding_slots;
use crate::src::common::globals::{INVALID_WASM_SIGNATURE_HASH, kDontAdaptArgumentsSentinel};
use crate::src::compiler::common_operator::{CommonOperatorBuilder, call_descriptor_of};
use crate::src::compiler::linkage::{
    CallDescriptor, CallDescriptorFlag, CallDescriptorKind, NO_CALLEE_SAVED, NO_CALLEE_SAVED_FP,
};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::OperatorProperty;
use crate::src::sandbox::code_entrypoint_tag::CODE_ENTRYPOINT_TAG_FOR_TESTING;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_linkage_tail_call;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_2, expect_false_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall {
    pub base: TestWithZone,
}

rt::derives!(LinkageTailCall, base: TestWithZone);

impl LinkageTailCall {
    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LINKAGE_TAIL_CALL_VTABLE));
    }

    #[inline]
    pub unsafe fn new_standard_call_descriptor(&self, locations: Ptr<LocationSignature>) -> Ptr<CallDescriptor> {
        // DCHECK(arraysize(kMachineTypes) >= locations->return_count() + locations->parameter_count());
        let mut stack_arguments: usize = 0;
        for i in 0..locations.parameter_count() {
            if locations.get_param(i).is_caller_frame_slot() {
                stack_arguments = stack_arguments.wrapping_add(1);
            }
        }
        let mut stack_returns: usize = 0;
        for i in 0..locations.return_count() {
            if locations.get_return(i).is_caller_frame_slot() {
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
        self.zone().make_call_descriptor(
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
            c"test-tail-call".p(),
            RegListBase::new(),
            stack_returns,
            INVALID_WASM_SIGNATURE_HASH,
            kDontAdaptArgumentsSentinel,
        )
    }

    #[inline]
    pub unsafe fn stack_location(&self, loc: i32) -> LinkageLocation {
        LinkageLocation::for_caller_frame_slot(loc.wrapping_neg(), MachineType::Pointer())
    }

    #[inline]
    pub unsafe fn register_location(&self, loc: i32) -> LinkageLocation {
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
    type_info: ptr::null(),
    slots: LinkageTailCallVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallEmptyToEmptyTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallEmptyToEmptyTest, base: LinkageTailCall);

impl LinkageTailCallEmptyToEmptyTest {
    pub unsafe fn test_body(&self) {
        let mut locations = LocationSignature::new(0, 0, Ptr::null());
        let desc = self.new_standard_call_descriptor(locations.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let op = common.call(desc);
        let node = Node::make(self.zone(), 1, op, 0, Ptr::null(), false);
        let callee = call_descriptor_of(node.op());
        expect_true!(
            desc.can_tail_call(callee),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc->CanTailCall(callee)",
            74
        );
        let stack_param_delta = callee.get_stack_parameter_delta(desc);
        expect_eq_2!(
            Ptr::to(&mut 0),
            stack_param_delta.p(),
            i32,
            i32,
            c"0",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            76
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0),
            c"EmptyToEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    67,
                ))
                .0,
            ),
            get_type_id_linkage_tail_call(),
            SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(),
                67,
            ),
            SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(),
                67,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallEmptyToEmptyTest>(
                    TestFactoryImpl::<LinkageTailCallEmptyToEmptyTest>::new_linkage_tail_call_empty_to_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LinkageTailCallEmptyToEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LINKAGE_TAIL_CALL_EMPTY_TO_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallEmptyToEmptyTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallSameReturnTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallSameReturnTest, base: LinkageTailCall);

impl LinkageTailCallSameReturnTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array: [LinkageLocation; 1] = [self.register_location(0)];
        let mut locations1 = LocationSignature::new(1, 0, location_array.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let desc2 = self.new_standard_call_descriptor(locations1.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, 0, Ptr::null(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            92
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        expect_eq_2!(
            Ptr::to(&mut 0),
            stack_param_delta.p(),
            i32,
            i32,
            c"0",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            94
        );
    }
}

pub static LINKAGE_TAIL_CALL_SAME_RETURN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_same_return_test_test_info() {
    *LINKAGE_TAIL_CALL_SAME_RETURN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0),
            c"SameReturn".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    80,
                ))
                .0,
            ),
            get_type_id_linkage_tail_call(),
            SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(),
                80,
            ),
            SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(),
                80,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallSameReturnTest>(
                    TestFactoryImpl::<LinkageTailCallSameReturnTest>::new_linkage_tail_call_same_return_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LinkageTailCallSameReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LINKAGE_TAIL_CALL_SAME_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
        type_info: ptr::null(),
        slots: LinkageTailCallSameReturnTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallDifferingReturnTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallDifferingReturnTest, base: LinkageTailCall);

impl LinkageTailCallDifferingReturnTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array1: [LinkageLocation; 1] = [self.register_location(0)];
        let mut locations1 = LocationSignature::new(1, 0, location_array1.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let mut location_array2: [LinkageLocation; 1] = [self.register_location(1)];
        let mut locations2 = LocationSignature::new(1, 0, location_array2.p().cast());
        let desc2 = self.new_standard_call_descriptor(locations2.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, 0, Ptr::null(), false);
        expect_false_2!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            112
        );
    }
}

pub static LINKAGE_TAIL_CALL_DIFFERING_RETURN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_differing_return_test_test_info() {
    *LINKAGE_TAIL_CALL_DIFFERING_RETURN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0),
            c"DifferingReturn".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    98,
                ))
                .0,
            ),
            get_type_id_linkage_tail_call(),
            SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(),
                98,
            ),
            SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(),
                98,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallDifferingReturnTest>(
                    TestFactoryImpl::<LinkageTailCallDifferingReturnTest>::new_linkage_tail_call_differing_return_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LinkageTailCallDifferingReturnTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LINKAGE_TAIL_CALL_DIFFERING_RETURN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallDifferingReturnTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterParametersCalleeTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallMoreRegisterParametersCalleeTest, base: LinkageTailCall);

impl LinkageTailCallMoreRegisterParametersCalleeTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array1: [LinkageLocation; 1] = [self.register_location(0)];
        let mut locations1 = LocationSignature::new(1, 0, location_array1.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let mut location_array2: [LinkageLocation; 2] = [self.register_location(0), self.register_location(0)];
        let mut locations2 = LocationSignature::new(1, 1, location_array2.p().cast());
        let desc2 = self.new_standard_call_descriptor(locations2.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, 0, Ptr::null(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            131
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        expect_eq_2!(
            Ptr::to(&mut 0),
            stack_param_delta.p(),
            i32,
            i32,
            c"0",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            133
        );
    }
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLEE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_more_register_parameters_callee_test_test_info() {
    *LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLEE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"MoreRegisterParametersCallee".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 116)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 116), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 116), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallMoreRegisterParametersCalleeTest>(TestFactoryImpl::<LinkageTailCallMoreRegisterParametersCalleeTest>::new_linkage_tail_call_more_register_parameters_callee_test())).0).release().cast())
    };
}

impl LinkageTailCallMoreRegisterParametersCalleeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLEE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallMoreRegisterParametersCalleeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterParametersCallerTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallMoreRegisterParametersCallerTest, base: LinkageTailCall);

impl LinkageTailCallMoreRegisterParametersCallerTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array1: [LinkageLocation; 2] = [self.register_location(0), self.register_location(0)];
        let mut locations1 = LocationSignature::new(1, 1, location_array1.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let mut location_array2: [LinkageLocation; 1] = [self.register_location(0)];
        let mut locations2 = LocationSignature::new(1, 0, location_array2.p().cast());
        let desc2 = self.new_standard_call_descriptor(locations2.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, 0, Ptr::null(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            152
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        expect_eq_2!(
            Ptr::to(&mut 0),
            stack_param_delta.p(),
            i32,
            i32,
            c"0",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            154
        );
    }
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_more_register_parameters_caller_test_test_info() {
    *LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"MoreRegisterParametersCaller".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 137)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 137), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 137), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallMoreRegisterParametersCallerTest>(TestFactoryImpl::<LinkageTailCallMoreRegisterParametersCallerTest>::new_linkage_tail_call_more_register_parameters_caller_test())).0).release().cast())
    };
}

impl LinkageTailCallMoreRegisterParametersCallerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TAIL_CALL_MORE_REGISTER_PARAMETERS_CALLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallMoreRegisterParametersCallerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterAndStackParametersCalleeTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallMoreRegisterAndStackParametersCalleeTest, base: LinkageTailCall);

impl LinkageTailCallMoreRegisterAndStackParametersCalleeTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array1: [LinkageLocation; 1] = [self.register_location(0)];
        let mut locations1 = LocationSignature::new(1, 0, location_array1.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let mut location_array2: [LinkageLocation; 4] =
            [self.register_location(0), self.register_location(0), self.register_location(1), self.stack_location(1)];
        let mut locations2 = LocationSignature::new(1, 3, location_array2.p().cast());
        let desc2 = self.new_standard_call_descriptor(locations2.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, 0, Ptr::null(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            173
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        // We might need to add padding slots to the callee arguments.
        let expected: i32 = 1i32.wrapping_add(argument_padding_slots(1));
        expect_eq_2!(
            expected.p(),
            stack_param_delta.p(),
            i32,
            i32,
            c"expected",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            177
        );
    }
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLEE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_more_register_and_stack_parameters_callee_test_test_info() {
    *LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLEE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"MoreRegisterAndStackParametersCallee".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 158), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallMoreRegisterAndStackParametersCalleeTest>(TestFactoryImpl::<LinkageTailCallMoreRegisterAndStackParametersCalleeTest>::new_linkage_tail_call_more_register_and_stack_parameters_callee_test())).0).release().cast())
    };
}

impl LinkageTailCallMoreRegisterAndStackParametersCalleeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLEE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallMoreRegisterAndStackParametersCalleeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMoreRegisterAndStackParametersCallerTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallMoreRegisterAndStackParametersCallerTest, base: LinkageTailCall);

impl LinkageTailCallMoreRegisterAndStackParametersCallerTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array: [LinkageLocation; 4] =
            [self.register_location(0), self.register_location(0), self.register_location(1), self.stack_location(1)];
        let mut locations1 = LocationSignature::new(1, 3, location_array.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let mut location_array2: [LinkageLocation; 1] = [self.register_location(0)];
        let mut locations2 = LocationSignature::new(1, 0, location_array2.p().cast());
        let desc2 = self.new_standard_call_descriptor(locations2.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, 0, Ptr::null(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            196
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        // We might need to drop padding slots from the caller's arguments.
        let expected: i32 = -1 - argument_padding_slots(1);
        expect_eq_2!(
            expected.p(),
            stack_param_delta.p(),
            i32,
            i32,
            c"expected",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            200
        );
    }
}

pub static LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_more_register_and_stack_parameters_caller_test_test_info() {
    *LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"MoreRegisterAndStackParametersCaller".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 181)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 181), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 181), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallMoreRegisterAndStackParametersCallerTest>(TestFactoryImpl::<LinkageTailCallMoreRegisterAndStackParametersCallerTest>::new_linkage_tail_call_more_register_and_stack_parameters_caller_test())).0).release().cast())
    };
}

impl LinkageTailCallMoreRegisterAndStackParametersCallerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TAIL_CALL_MORE_REGISTER_AND_STACK_PARAMETERS_CALLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallMoreRegisterAndStackParametersCallerTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallMatchingStackParametersTest, base: LinkageTailCall);

impl LinkageTailCallMatchingStackParametersTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array: [LinkageLocation; 4] =
            [self.register_location(0), self.stack_location(3), self.stack_location(2), self.stack_location(1)];
        let mut locations1 = LocationSignature::new(1, 3, location_array.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let desc2 = self.new_standard_call_descriptor(locations1.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let p0 = Node::make(self.zone(), 0, Ptr::null(), 0, Ptr::null(), false);
        let p1 = Node::make(self.zone(), 0, common.parameter(0, Ptr::null()), 0, Ptr::null(), false);
        let p2 = Node::make(self.zone(), 0, common.parameter(1, Ptr::null()), 0, Ptr::null(), false);
        let p3 = Node::make(self.zone(), 0, common.parameter(2, Ptr::null()), 0, Ptr::null(), false);
        let mut parameters: [Ptr<Node>; 4] = [p0, p1, p2, p3];
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, arraysize_2!(parameters), parameters.p().cast(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            224
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        expect_eq_2!(
            Ptr::to(&mut 0),
            stack_param_delta.p(),
            i32,
            i32,
            c"0",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            226
        );
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"MatchingStackParameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 204)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 204), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 204), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallMatchingStackParametersTest>(TestFactoryImpl::<LinkageTailCallMatchingStackParametersTest>::new_linkage_tail_call_matching_stack_parameters_test())).0).release().cast())
    };
}

impl LinkageTailCallMatchingStackParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallMatchingStackParametersTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallNonMatchingStackParametersTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallNonMatchingStackParametersTest, base: LinkageTailCall);

impl LinkageTailCallNonMatchingStackParametersTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array: [LinkageLocation; 4] =
            [self.register_location(0), self.stack_location(3), self.stack_location(2), self.stack_location(1)];
        let mut locations1 = LocationSignature::new(1, 3, location_array.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let desc2 = self.new_standard_call_descriptor(locations1.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let p0 = Node::make(self.zone(), 0, Ptr::null(), 0, Ptr::null(), false);
        let p1 = Node::make(self.zone(), 0, common.parameter(0, Ptr::null()), 0, Ptr::null(), false);
        let p2 = Node::make(self.zone(), 0, common.parameter(2, Ptr::null()), 0, Ptr::null(), false);
        let p3 = Node::make(self.zone(), 0, common.parameter(1, Ptr::null()), 0, Ptr::null(), false);
        let mut parameters: [Ptr<Node>; 4] = [p0, p1, p2, p3];
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, arraysize_2!(parameters), parameters.p().cast(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            250
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        expect_eq_2!(
            Ptr::to(&mut 0),
            stack_param_delta.p(),
            i32,
            i32,
            c"0",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            252
        );
    }
}

pub static LINKAGE_TAIL_CALL_NON_MATCHING_STACK_PARAMETERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_non_matching_stack_parameters_test_test_info() {
    *LINKAGE_TAIL_CALL_NON_MATCHING_STACK_PARAMETERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"NonMatchingStackParameters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 230)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 230), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 230), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallNonMatchingStackParametersTest>(TestFactoryImpl::<LinkageTailCallNonMatchingStackParametersTest>::new_linkage_tail_call_non_matching_stack_parameters_test())).0).release().cast())
    };
}

impl LinkageTailCallNonMatchingStackParametersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TAIL_CALL_NON_MATCHING_STACK_PARAMETERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallNonMatchingStackParametersTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCallerRegistersTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallMatchingStackParametersExtraCallerRegistersTest, base: LinkageTailCall);

impl LinkageTailCallMatchingStackParametersExtraCallerRegistersTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            self.register_location(0),
            self.stack_location(3),
            self.stack_location(2),
            self.stack_location(1),
            self.register_location(0),
            self.register_location(1),
        ];
        let mut locations1 = LocationSignature::new(1, 5, location_array.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let desc2 = self.new_standard_call_descriptor(locations1.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let p0 = Node::make(self.zone(), 0, Ptr::null(), 0, Ptr::null(), false);
        let p1 = Node::make(self.zone(), 0, common.parameter(0, Ptr::null()), 0, Ptr::null(), false);
        let p2 = Node::make(self.zone(), 0, common.parameter(1, Ptr::null()), 0, Ptr::null(), false);
        let p3 = Node::make(self.zone(), 0, common.parameter(2, Ptr::null()), 0, Ptr::null(), false);
        let mut parameters: [Ptr<Node>; 4] = [p0, p1, p2, p3];
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, arraysize_2!(parameters), parameters.p().cast(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            277
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        expect_eq_2!(
            Ptr::to(&mut 0),
            stack_param_delta.p(),
            i32,
            i32,
            c"0",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            279
        );
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_extra_caller_registers_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"MatchingStackParametersExtraCallerRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 256)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 256), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallMatchingStackParametersExtraCallerRegistersTest>(TestFactoryImpl::<LinkageTailCallMatchingStackParametersExtraCallerRegistersTest>::new_linkage_tail_call_matching_stack_parameters_extra_caller_registers_test())).0).release().cast())
    };
}

impl LinkageTailCallMatchingStackParametersExtraCallerRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallMatchingStackParametersExtraCallerRegistersTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest, base: LinkageTailCall);

impl LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            self.register_location(0),
            self.stack_location(3),
            self.stack_location(2),
            self.stack_location(1),
            self.register_location(0),
            self.register_location(1),
        ];
        let mut locations1 = LocationSignature::new(1, 3, location_array.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let desc2 = self.new_standard_call_descriptor(locations1.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let p0 = Node::make(self.zone(), 0, Ptr::null(), 0, Ptr::null(), false);
        let p1 = Node::make(self.zone(), 0, common.parameter(0, Ptr::null()), 0, Ptr::null(), false);
        let p2 = Node::make(self.zone(), 0, common.parameter(1, Ptr::null()), 0, Ptr::null(), false);
        let p3 = Node::make(self.zone(), 0, common.parameter(2, Ptr::null()), 0, Ptr::null(), false);
        let p4 = Node::make(self.zone(), 0, common.parameter(3, Ptr::null()), 0, Ptr::null(), false);
        let mut parameters: [Ptr<Node>; 5] = [p0, p1, p2, p3, p4];
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, arraysize_2!(parameters), parameters.p().cast(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            305
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        expect_eq_2!(
            Ptr::to(&mut 0),
            stack_param_delta.p(),
            i32,
            i32,
            c"0",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            307
        );
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_extra_callee_registers_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"MatchingStackParametersExtraCalleeRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 283)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 283), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 283), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallMatchingStackParametersExtraCalleeRegistersTest>(TestFactoryImpl::<LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest>::new_linkage_tail_call_matching_stack_parameters_extra_callee_registers_test())).0).release().cast())
    };
}

impl LinkageTailCallMatchingStackParametersExtraCalleeRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallMatchingStackParametersExtraCalleeRegistersTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest, base: LinkageTailCall);

impl LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            self.register_location(0),
            self.stack_location(3),
            self.stack_location(2),
            self.stack_location(1),
            self.register_location(0),
            self.stack_location(4),
        ];
        let mut locations1 = LocationSignature::new(1, 5, location_array.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let mut locations2 = LocationSignature::new(1, 3, location_array.p().cast());
        let desc2 = self.new_standard_call_descriptor(locations2.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let p0 = Node::make(self.zone(), 0, Ptr::null(), 0, Ptr::null(), false);
        let p1 = Node::make(self.zone(), 0, common.parameter(0, Ptr::null()), 0, Ptr::null(), false);
        let p2 = Node::make(self.zone(), 0, common.parameter(1, Ptr::null()), 0, Ptr::null(), false);
        let p3 = Node::make(self.zone(), 0, common.parameter(2, Ptr::null()), 0, Ptr::null(), false);
        let p4 = Node::make(self.zone(), 0, common.parameter(3, Ptr::null()), 0, Ptr::null(), false);
        let mut parameters: [Ptr<Node>; 5] = [p0, p1, p2, p3, p4];
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, arraysize_2!(parameters), parameters.p().cast(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            333
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        // We might need to add padding slots to the callee arguments.
        let expected = argument_padding_slots(1).wrapping_sub(1);
        expect_eq_2!(
            expected.p(),
            stack_param_delta.p(),
            i32,
            i32,
            c"expected",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            337
        );
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_AND_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_extra_caller_registers_and_stack_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_AND_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"MatchingStackParametersExtraCallerRegistersAndStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 311)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 311), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 311), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest>(TestFactoryImpl::<LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest>::new_linkage_tail_call_matching_stack_parameters_extra_caller_registers_and_stack_test())).0).release().cast())
    };
}

impl LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLER_REGISTERS_AND_STACK_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallMatchingStackParametersExtraCallerRegistersAndStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest {
    pub base: LinkageTailCall,
}

rt::derives!(LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest, base: LinkageTailCall);

impl LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest {
    pub unsafe fn test_body(&self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            self.register_location(0),
            self.stack_location(3),
            self.stack_location(2),
            self.register_location(0),
            self.register_location(1),
            self.stack_location(4),
        ];
        let mut locations1 = LocationSignature::new(1, 3, location_array.p().cast());
        let desc1 = self.new_standard_call_descriptor(locations1.p());
        // Callee
        let mut locations2 = LocationSignature::new(1, 5, location_array.p().cast());
        let desc2 = self.new_standard_call_descriptor(locations2.p());
        rt::local!(common = CommonOperatorBuilder::construct(self.zone()));
        let p0 = Node::make(self.zone(), 0, Ptr::null(), 0, Ptr::null(), false);
        let p1 = Node::make(self.zone(), 0, common.parameter(0, Ptr::null()), 0, Ptr::null(), false);
        let p2 = Node::make(self.zone(), 0, common.parameter(1, Ptr::null()), 0, Ptr::null(), false);
        let p3 = Node::make(self.zone(), 0, common.parameter(2, Ptr::null()), 0, Ptr::null(), false);
        let p4 = Node::make(self.zone(), 0, common.parameter(3, Ptr::null()), 0, Ptr::null(), false);
        let mut parameters: [Ptr<Node>; 5] = [p0, p1, p2, p3, p4];
        let op = common.call(desc2);
        let node = Node::make(self.zone(), 1, op, arraysize_2!(parameters), parameters.p().cast(), false);
        expect_true!(
            desc1.can_tail_call(call_descriptor_of(node.op())),
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            c"desc1->CanTailCall(CallDescriptorOf(node->op()))",
            363
        );
        let stack_param_delta = desc2.get_stack_parameter_delta(desc1);
        // We might need to drop padding slots from the caller's arguments.
        let expected: i32 = 1i32.wrapping_sub(argument_padding_slots(1));
        expect_eq_2!(
            expected.p(),
            stack_param_delta.p(),
            i32,
            i32,
            c"expected",
            c"stack_param_delta",
            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc",
            367
        );
    }
}

pub static LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_AND_STACK_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_linkage_tail_call_matching_stack_parameters_extra_callee_registers_and_stack_test_test_info() {
    *LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_AND_STACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LinkageTailCall".p(), rt::zeroed!(allocator<i8>))).0), c"MatchingStackParametersExtraCalleeRegistersAndStack".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 341)).0), get_type_id_linkage_tail_call(), SuiteApiResolver::<LinkageTailCall>::get_set_up_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 341), SuiteApiResolver::<LinkageTailCall>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".p(), 341), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest>(TestFactoryImpl::<LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest>::new_linkage_tail_call_matching_stack_parameters_extra_callee_registers_and_stack_test())).0).release().cast())
    };
}

impl LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LinkageTailCall::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            LINKAGE_TAIL_CALL_MATCHING_STACK_PARAMETERS_EXTRA_CALLEE_REGISTERS_AND_STACK_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LinkageTailCall::destroy(self); }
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
    type_info: ptr::null(),
    slots: LinkageTailCallMatchingStackParametersExtraCalleeRegistersAndStackTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
