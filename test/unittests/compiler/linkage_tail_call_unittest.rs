// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/linkage-tail-call-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2b3b_02b3b, __Cr_unique_ptr_2b3b_b2b3b, __Cr_unique_ptr_3560_43560, make_unique_T_712,
    unique_ptr_2a63, unique_ptr_2eb7, unique_ptr_6352, unique_ptr_7812, unique_ptr_7eef, unique_ptr_83f0,
    unique_ptr_a0e0, unique_ptr_ac79, unique_ptr_d133, unique_ptr_ee06,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::Flags;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::Signature;
use crate::src::codegen::x64::register_x64::{ArgumentPaddingSlots, Register};
use crate::src::common::globals::{kDontAdaptArgumentsSentinel, kInvalidWasmSignatureHash};
use crate::src::compiler::common_operator::{CallDescriptorOf, CommonOperatorBuilder};
use crate::src::compiler::linkage::{CallDescriptor, kNoCalleeSaved, kNoCalleeSavedFp};
use crate::src::compiler::node::Node;
use crate::src::compiler::operator::Operator;
use crate::src::sandbox::code_entrypoint_tag::kCodeEntrypointTagForTesting;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_LinkageTailCall;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall),
    pub delete: unsafe fn(*mut LinkageTailCall),
    pub SetUp: unsafe fn(*mut LinkageTailCall),
    pub TearDown: unsafe fn(*mut LinkageTailCall),
    pub TestBody: unsafe fn(*mut LinkageTailCall),
    pub Setup: unsafe fn(*mut LinkageTailCall) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_VTABLE: rt::Const<(rt::VTable<LinkageTailCall_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_vtable {
        destroy: LinkageTailCall::dtor,
        delete: |p0| unsafe {
            LinkageTailCall::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const LinkageTailCall_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn NewStandardCallDescriptor(
        this: *mut Self,
        locations: *mut Signature<LinkageLocation>,
    ) -> *mut CallDescriptor {
        let mut stack_arguments: usize = 0;
        for i in 0..Signature::<LinkageLocation>::parameter_count(locations) {
            if Signature::<LinkageLocation>::GetParam(locations, i).IsCallerFrameSlot() {
                stack_arguments = stack_arguments.wrapping_add(1);
            }
        }
        let mut stack_returns: usize = 0;
        for i in 0..Signature::<LinkageLocation>::return_count(locations) {
            if Signature::<LinkageLocation>::GetReturn(locations, i).IsCallerFrameSlot() {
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
        Zone::New_CallDescriptor(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            CallDescriptor::kCallCodeObject,
            kCodeEntrypointTagForTesting,
            MachineType::AnyTagged(),
            LinkageLocation::ForAnyRegister(MachineType::Pointer()),
            locations,
            stack_arguments,
            <Flags<u8>>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
            kNoCalleeSaved,
            kNoCalleeSavedFp,
            <Flags<u32>>::base_new_T_a7beb(/* flags, */ CallDescriptor::kNoFlags),
            c"test-tail-call".as_ptr(),
            RegListBase::<Register>::new(),
            stack_returns,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        )
    }

    #[inline]
    pub unsafe fn StackLocation(this: *mut Self, loc: i32) -> LinkageLocation {
        LinkageLocation::ForCallerFrameSlot(loc.wrapping_neg(), MachineType::Pointer())
    }

    #[inline]
    pub unsafe fn RegisterLocation(this: *mut Self, loc: i32) -> LinkageLocation {
        LinkageLocation::ForRegister(loc, MachineType::Pointer())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_EmptyToEmpty_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_EmptyToEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_EmptyToEmpty_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_EmptyToEmpty_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_EmptyToEmpty_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_EmptyToEmpty_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_EmptyToEmpty_Test),
    pub Setup: unsafe fn(*mut LinkageTailCall_EmptyToEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_EmptyToEmpty_Test_VTABLE: rt::Const<
    (rt::VTable<LinkageTailCall_EmptyToEmpty_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_EmptyToEmpty_Test_vtable {
        destroy: LinkageTailCall_EmptyToEmpty_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_EmptyToEmpty_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_EmptyToEmpty_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_EmptyToEmpty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_EmptyToEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut locations = Signature::<LinkageLocation>::new(0, 0, std::ptr::null::<LinkageLocation>());
        let desc = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let op = CommonOperatorBuilder::Call(common, desc);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let callee = CallDescriptorOf(Node::op(node));
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(desc, callee)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc->CanTailCall(callee)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(callee, desc);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_EmptyToEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_EmptyToEmpty_Test_test_info_() {
    *LinkageTailCall_EmptyToEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7812);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyToEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    67,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                67,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                67,
            ),
            unique_ptr_7812::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTailCall_EmptyToEmpty_Test>>(TestFactoryImpl::<
                    LinkageTailCall_EmptyToEmpty_Test,
                >::internal_new_0568d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_EmptyToEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_SameReturn_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_SameReturn_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_SameReturn_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_SameReturn_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_SameReturn_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_SameReturn_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_SameReturn_Test),
    pub Setup: unsafe fn(*mut LinkageTailCall_SameReturn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_SameReturn_Test_VTABLE: rt::Const<(rt::VTable<LinkageTailCall_SameReturn_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LinkageTailCall_SameReturn_Test_vtable {
            destroy: LinkageTailCall_SameReturn_Test::dtor,
            delete: |p0| unsafe {
                LinkageTailCall_SameReturn_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LinkageTailCall_SameReturn_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LinkageTailCall_SameReturn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_SameReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 1] =
            [LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0)];
        let mut locations1 = Signature::<LinkageLocation>::new(1, 0, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_SameReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_SameReturn_Test_test_info_() {
    *LinkageTailCall_SameReturn_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2b3b_02b3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SameReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    80,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                80,
            ),
            __Cr_unique_ptr_2b3b_02b3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTailCall_SameReturn_Test>>(TestFactoryImpl::<
                    LinkageTailCall_SameReturn_Test,
                >::internal_new_abed3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_SameReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_DifferingReturn_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_DifferingReturn_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_DifferingReturn_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_DifferingReturn_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_DifferingReturn_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_DifferingReturn_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_DifferingReturn_Test),
    pub Setup: unsafe fn(*mut LinkageTailCall_DifferingReturn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_DifferingReturn_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_DifferingReturn_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_DifferingReturn_Test_vtable {
        destroy: LinkageTailCall_DifferingReturn_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_DifferingReturn_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_DifferingReturn_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_DifferingReturn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_DifferingReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array1: [LinkageLocation; 1] =
            [LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0)];
        let mut locations1 =
            Signature::<LinkageLocation>::new(1, 0, &raw mut location_array1 as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 1] =
            [LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 1)];
        let mut locations2 =
            Signature::<LinkageLocation>::new(1, 0, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static LinkageTailCall_DifferingReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_DifferingReturn_Test_test_info_() {
    *LinkageTailCall_DifferingReturn_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d133);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DifferingReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    98,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                98,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                98,
            ),
            unique_ptr_d133::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<LinkageTailCall_DifferingReturn_Test>>(TestFactoryImpl::<
                        LinkageTailCall_DifferingReturn_Test,
                    >::internal_new_b48b4(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_DifferingReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MoreRegisterParametersCallee_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MoreRegisterParametersCallee_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCallee_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCallee_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCallee_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCallee_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCallee_Test),
    pub Setup:
        unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCallee_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_MoreRegisterParametersCallee_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_MoreRegisterParametersCallee_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_MoreRegisterParametersCallee_Test_vtable {
        destroy: LinkageTailCall_MoreRegisterParametersCallee_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_MoreRegisterParametersCallee_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_MoreRegisterParametersCallee_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_MoreRegisterParametersCallee_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_MoreRegisterParametersCallee_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array1: [LinkageLocation; 1] =
            [LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0)];
        let mut locations1 =
            Signature::<LinkageLocation>::new(1, 0, &raw mut location_array1 as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 2] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
        ];
        let mut locations2 =
            Signature::<LinkageLocation>::new(1, 1, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_MoreRegisterParametersCallee_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_MoreRegisterParametersCallee_Test_test_info_() {
    *LinkageTailCall_MoreRegisterParametersCallee_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2b3b_b2b3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoreRegisterParametersCallee".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                116,
            ),
            __Cr_unique_ptr_2b3b_b2b3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTailCall_MoreRegisterParametersCallee_Test>>(
                    TestFactoryImpl::<LinkageTailCall_MoreRegisterParametersCallee_Test>::internal_new_1f795(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_MoreRegisterParametersCallee_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MoreRegisterParametersCaller_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MoreRegisterParametersCaller_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCaller_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCaller_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCaller_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCaller_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCaller_Test),
    pub Setup:
        unsafe fn(*mut LinkageTailCall_MoreRegisterParametersCaller_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_MoreRegisterParametersCaller_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_MoreRegisterParametersCaller_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_MoreRegisterParametersCaller_Test_vtable {
        destroy: LinkageTailCall_MoreRegisterParametersCaller_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_MoreRegisterParametersCaller_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_MoreRegisterParametersCaller_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_MoreRegisterParametersCaller_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_MoreRegisterParametersCaller_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array1: [LinkageLocation; 2] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
        ];
        let mut locations1 =
            Signature::<LinkageLocation>::new(1, 1, &raw mut location_array1 as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 1] =
            [LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0)];
        let mut locations2 =
            Signature::<LinkageLocation>::new(1, 0, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_MoreRegisterParametersCaller_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_MoreRegisterParametersCaller_Test_test_info_() {
    *LinkageTailCall_MoreRegisterParametersCaller_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_83f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoreRegisterParametersCaller".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    137,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                137,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                137,
            ),
            unique_ptr_83f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTailCall_MoreRegisterParametersCaller_Test>>(
                    TestFactoryImpl::<LinkageTailCall_MoreRegisterParametersCaller_Test>::internal_new_1add9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_MoreRegisterParametersCaller_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MoreRegisterAndStackParametersCallee_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MoreRegisterAndStackParametersCallee_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCallee_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCallee_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCallee_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCallee_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCallee_Test),
    pub Setup: unsafe fn(
        *mut LinkageTailCall_MoreRegisterAndStackParametersCallee_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_MoreRegisterAndStackParametersCallee_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_MoreRegisterAndStackParametersCallee_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_MoreRegisterAndStackParametersCallee_Test_vtable {
        destroy: LinkageTailCall_MoreRegisterAndStackParametersCallee_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_MoreRegisterAndStackParametersCallee_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_MoreRegisterAndStackParametersCallee_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_MoreRegisterAndStackParametersCallee_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_MoreRegisterAndStackParametersCallee_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array1: [LinkageLocation; 1] =
            [LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0)];
        let mut locations1 =
            Signature::<LinkageLocation>::new(1, 0, &raw mut location_array1 as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 4] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 1),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 1),
        ];
        let mut locations2 =
            Signature::<LinkageLocation>::new(1, 3, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        173,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        // We might need to add padding slots to the callee arguments.
        let expected: i32 = 1i32.wrapping_add(ArgumentPaddingSlots(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &raw const expected,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_MoreRegisterAndStackParametersCallee_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_MoreRegisterAndStackParametersCallee_Test_test_info_() {
    *LinkageTailCall_MoreRegisterAndStackParametersCallee_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ac79);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoreRegisterAndStackParametersCallee".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_ac79::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LinkageTailCall_MoreRegisterAndStackParametersCallee_Test>,
                >(TestFactoryImpl::<
                    LinkageTailCall_MoreRegisterAndStackParametersCallee_Test,
                >::internal_new_e93f0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_MoreRegisterAndStackParametersCallee_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MoreRegisterAndStackParametersCaller_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MoreRegisterAndStackParametersCaller_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCaller_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCaller_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCaller_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCaller_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_MoreRegisterAndStackParametersCaller_Test),
    pub Setup: unsafe fn(
        *mut LinkageTailCall_MoreRegisterAndStackParametersCaller_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_MoreRegisterAndStackParametersCaller_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_MoreRegisterAndStackParametersCaller_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_MoreRegisterAndStackParametersCaller_Test_vtable {
        destroy: LinkageTailCall_MoreRegisterAndStackParametersCaller_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_MoreRegisterAndStackParametersCaller_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_MoreRegisterAndStackParametersCaller_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_MoreRegisterAndStackParametersCaller_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_MoreRegisterAndStackParametersCaller_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 4] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 1),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = Signature::<LinkageLocation>::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut location_array2: [LinkageLocation; 1] =
            [LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0)];
        let mut locations2 =
            Signature::<LinkageLocation>::new(1, 0, &raw mut location_array2 as *const LinkageLocation);
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        // We might need to drop padding slots from the caller's arguments.
        let expected: i32 = (-1i32).wrapping_sub(ArgumentPaddingSlots(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &raw const expected,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_MoreRegisterAndStackParametersCaller_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_MoreRegisterAndStackParametersCaller_Test_test_info_() {
    *LinkageTailCall_MoreRegisterAndStackParametersCaller_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6352);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoreRegisterAndStackParametersCaller".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    181,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                181,
            ),
            unique_ptr_6352::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LinkageTailCall_MoreRegisterAndStackParametersCaller_Test>,
                >(TestFactoryImpl::<
                    LinkageTailCall_MoreRegisterAndStackParametersCaller_Test,
                >::internal_new_3a7ee());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_MoreRegisterAndStackParametersCaller_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParameters_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParameters_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_MatchingStackParameters_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_MatchingStackParameters_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_MatchingStackParameters_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_MatchingStackParameters_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_MatchingStackParameters_Test),
    pub Setup: unsafe fn(*mut LinkageTailCall_MatchingStackParameters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_MatchingStackParameters_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_MatchingStackParameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_MatchingStackParameters_Test_vtable {
        destroy: LinkageTailCall_MatchingStackParameters_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_MatchingStackParameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_MatchingStackParameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_MatchingStackParameters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_MatchingStackParameters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 4] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 3),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 2),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = Signature::<LinkageLocation>::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let p0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 4] = [p0, p1, p2, p3];
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            rt::len(&raw const parameters) as i32,
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_MatchingStackParameters_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_MatchingStackParameters_Test_test_info_() {
    *LinkageTailCall_MatchingStackParameters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee06);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MatchingStackParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    204,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                204,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                204,
            ),
            unique_ptr_ee06::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTailCall_MatchingStackParameters_Test>>(
                    TestFactoryImpl::<LinkageTailCall_MatchingStackParameters_Test>::internal_new_7ea41(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_MatchingStackParameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_NonMatchingStackParameters_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_NonMatchingStackParameters_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_NonMatchingStackParameters_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_NonMatchingStackParameters_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_NonMatchingStackParameters_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_NonMatchingStackParameters_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_NonMatchingStackParameters_Test),
    pub Setup:
        unsafe fn(*mut LinkageTailCall_NonMatchingStackParameters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_NonMatchingStackParameters_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_NonMatchingStackParameters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_NonMatchingStackParameters_Test_vtable {
        destroy: LinkageTailCall_NonMatchingStackParameters_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_NonMatchingStackParameters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_NonMatchingStackParameters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_NonMatchingStackParameters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_NonMatchingStackParameters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 4] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 3),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 2),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = Signature::<LinkageLocation>::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let p0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 4] = [p0, p1, p2, p3];
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            rt::len(&raw const parameters) as i32,
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        250,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_NonMatchingStackParameters_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_NonMatchingStackParameters_Test_test_info_() {
    *LinkageTailCall_NonMatchingStackParameters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2eb7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NonMatchingStackParameters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    230,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                230,
            ),
            unique_ptr_2eb7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LinkageTailCall_NonMatchingStackParameters_Test>>(
                    TestFactoryImpl::<LinkageTailCall_NonMatchingStackParameters_Test>::internal_new_40d9b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_NonMatchingStackParameters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test),
    pub Setup: unsafe fn(
        *mut LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test_vtable {
        destroy: LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 3),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 2),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 1),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = Signature::<LinkageLocation>::new(1, 5, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let p0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 4] = [p0, p1, p2, p3];
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            rt::len(&raw const parameters) as i32,
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        277,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        279,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test_test_info_() {
    *LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a0e0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MatchingStackParametersExtraCallerRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                256,
            ),
            unique_ptr_a0e0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test>,
                >(TestFactoryImpl::<
                    LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test,
                >::internal_new_8056e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_MatchingStackParametersExtraCallerRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test),
    pub Setup: unsafe fn(
        *mut LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test_vtable {
        destroy: LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 3),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 2),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 1),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 1),
        ];
        let mut locations1 = Signature::<LinkageLocation>::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let p0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p4 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 3, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 5] = [p0, p1, p2, p3, p4];
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            rt::len(&raw const parameters) as i32,
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        305,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &0,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        307,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test_test_info_() {
    *LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7eef);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MatchingStackParametersExtraCalleeRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    283,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                283,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                283,
            ),
            unique_ptr_7eef::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test>,
                >(TestFactoryImpl::<
                    LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test,
                >::internal_new_31fc3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_MatchingStackParametersExtraCalleeRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test),
    pub Setup: unsafe fn(
        *mut LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test_vtable {
        destroy: LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 3),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 2),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 1),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 4),
        ];
        let mut locations1 = Signature::<LinkageLocation>::new(1, 5, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut locations2 = Signature::<LinkageLocation>::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let p0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p4 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 3, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 5] = [p0, p1, p2, p3, p4];
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            rt::len(&raw const parameters) as i32,
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        333,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        // We might need to add padding slots to the callee arguments.
        let expected = ArgumentPaddingSlots(1).wrapping_sub(1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &raw const expected,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        337,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test_test_info_() {
    *LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3560_43560);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MatchingStackParametersExtraCallerRegistersAndStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    311,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                311,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                311,
            ),
            __Cr_unique_ptr_3560_43560::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test>,
                >(TestFactoryImpl::<
                    LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test,
                >::internal_new_4fc21());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_MatchingStackParametersExtraCallerRegistersAndStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test {
    pub base: LinkageTailCall,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test_vtable {
    pub destroy: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test),
    pub delete: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test),
    pub SetUp: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test),
    pub TearDown: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test),
    pub TestBody: unsafe fn(*mut LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test),
    pub Setup: unsafe fn(
        *mut LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test_VTABLE: rt::Const<(
    rt::VTable<LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test_vtable {
        destroy: LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test::dtor,
        delete: |p0| unsafe {
            LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LinkageTailCall::ctor(this as *mut LinkageTailCall);
        *(this as *mut *const rt::Table) =
            &raw const LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Caller
        let mut location_array: [LinkageLocation; 6] = [
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 3),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 2),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 0),
            LinkageTailCall::RegisterLocation(this as *mut LinkageTailCall, 1),
            LinkageTailCall::StackLocation(this as *mut LinkageTailCall, 4),
        ];
        let mut locations1 = Signature::<LinkageLocation>::new(1, 3, &raw mut location_array as *const LinkageLocation);
        let desc1 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations1);
        // Callee
        let mut locations2 = Signature::<LinkageLocation>::new(1, 5, &raw mut location_array as *const LinkageLocation);
        let desc2 = LinkageTailCall::NewStandardCallDescriptor(this as *mut LinkageTailCall, &raw mut locations2);
        rt::local!(common, CommonOperatorBuilder);
        CommonOperatorBuilder::ctor(
            common,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        let p0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            std::ptr::null::<Operator>(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 0, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p2 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 1, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p3 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 2, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let p4 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            CommonOperatorBuilder::Parameter(common, 3, std::ptr::null::<i8>()),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let mut parameters: [*mut Node; 5] = [p0, p1, p2, p3, p4];
        let op = CommonOperatorBuilder::Call(common, desc2);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            op,
            rt::len(&raw const parameters) as i32,
            &raw mut parameters as *const *mut Node,
            false,
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(CallDescriptor::CanTailCall(
                    desc1,
                    CallDescriptorOf(Node::op(node)),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            __size_: 59,
                            _of: std::marker::PhantomData,
                        },
                        363,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"desc1->CanTailCall(CallDescriptorOf(node->op()))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let stack_param_delta = CallDescriptor::GetStackParameterDelta(desc2, desc1);
        // We might need to drop padding slots from the caller's arguments.
        let expected: i32 = 1i32.wrapping_sub(ArgumentPaddingSlots(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"expected".as_ptr(),
                c"stack_param_delta".as_ptr(),
                &raw const expected,
                &raw const stack_param_delta,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test_test_info_() {
    *LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2a63);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LinkageTailCall".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MatchingStackParametersExtraCalleeRegistersAndStack".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    341,
                );
                t_2.live()
            },
            GetTypeId_LinkageTailCall(),
            SuiteApiResolver::<LinkageTailCall>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                341,
            ),
            SuiteApiResolver::<LinkageTailCall>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/linkage-tail-call-unittest.cc".as_ptr(),
                341,
            ),
            unique_ptr_2a63::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test>,
                >(TestFactoryImpl::<
                    LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test,
                >::internal_new_a8315());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LinkageTailCall_MatchingStackParametersExtraCalleeRegistersAndStack_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LinkageTailCall::dtor(this as *mut LinkageTailCall); }
}
